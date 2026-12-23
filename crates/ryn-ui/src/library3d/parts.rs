//! The parts of the 3D library that draw over the scene: the bar, the cards, the
//! search, and the panel.

use super::*;

/// The left edge of the top bar: on macOS right of the window controls of the system, on
/// Linux and Windows 20 px in. The system draws its controls at their size under the `zoom` of Larger
/// text, so their part of the edge is smaller by the zoom in the units of the layout
/// (`crate::window::bar_lead`). The layout tests draw the chrome of Linux on any system
/// (`chrome::simulate`).
pub fn bar_left(chrome: crate::chrome::Chrome, zoom: f32) -> f32 {
    if !cfg!(target_os = "macos") || chrome.client {
        BAR_LEFT_LINUX
    } else {
        BAR_LEFT - crate::window::bar_lead(1.0) + crate::window::bar_lead(zoom)
    }
}

impl Library3dView {
    /// The top bar (`.l3bar`): "‹ Library", the tier and the number of books, the search,
    /// and "?". On Linux, a press on the free part of the bar (the tier and its count)
    /// moves the window (`chrome::drag_area`); the buttons keep their presses.
    pub(super) fn render_bar(
        &self,
        t: &Theme,
        chrome: crate::chrome::Chrome,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let colors = &t.colors;
        // With Stronger contrast the bar has a line of the ink colour, and its secondary text
        // is in the ink colour (`Library3dKeyboard.dc.html`, `.hud.hc`).
        let strong = crate::a11y::stronger_contrast(cx);
        let plain = |id: &'static str| {
            ui::button(id, Kind::Ghost)
                .size(Size::Small)
                .build(t)
                .h(px(28.))
                .px(px(9.))
                .rounded(px(7.))
                .text_size(px(13.5))
        };
        let back = plain("library3d-back")
            .debug_selector(|| "library3d-back".into())
            // The way out: a screen reader names it, with its key.
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, state::back_name())
                    .shortcut(ryn_text::text!("library3d-key-esc")),
            )
            .gap(px(7.))
            .child(icon(Icon::Back, 14., c(colors.icon)))
            .child(ryn_text::text!("library3d-back-label"))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.leave(cx)));
        let tier = div()
            .debug_selector(|| "library3d-tier".into())
            .flex()
            .items_baseline()
            .gap(px(7.))
            .pl(px(6.))
            .pr(px(10.))
            .whitespace_nowrap()
            .child(
                div()
                    .font_weight(FontWeight(600.))
                    .child(self.screen.tier.map_or("", Tier::label)),
            )
            .child(
                div()
                    .tnum()
                    .text_size(px(12.5))
                    .text_color(c(if strong { colors.ink } else { colors.ink_2 }))
                    .child(state::book_count(self.screen.count)),
            );
        let search = plain("library3d-search")
            .a11y(
                gpui::A11y::labeled(gpui::Role::Button, ryn_text::text!("library3d-search"))
                    .shortcut("/"),
            )
            .debug_selector(|| "library3d-search".into())
            .gap(px(7.))
            .child(icon(Icon::Search, 14., c(colors.icon)))
            .child(ui::kbd(t, "/").ml(px(4.)))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_search(window, cx)));
        let help = plain("library3d-help")
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    ryn_text::text!("library3d-show-controls"),
                )
                .shortcut("?"),
            )
            .debug_selector(|| "library3d-help".into())
            .w(px(28.))
            .px_0()
            .child(icon(Icon::Help, 15., c(colors.icon)))
            .tooltip(|_, cx| {
                cx.new(|_| ui::Tooltip(ryn_text::text!("library3d-show-controls").into()))
                    .into()
            })
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.show_controls(cx)));
        crate::chrome::drag_area(div().id("library3d-bar"))
            .debug_selector(|| "library3d-bar".into())
            .occlude()
            .absolute()
            .left(px(bar_left(chrome, crate::a11y::zoom(cx))))
            .top(px(BAR_TOP))
            .h(px(BAR_HEIGHT))
            .flex()
            .items_center()
            .gap(px(2.))
            .px(px(3.))
            .rounded(px(10.))
            .bg(c(colors.panel))
            .shadow(shadows(t.shadow.pop))
            .when(strong, |d| d.border(px(1.5)).border_color(c(colors.ink)))
            .child(back)
            .child(div().w(px(1.)).h(px(18.)).mx(px(2.)).bg(c(colors.line)))
            .child(tier)
            .child(search)
            .child(help)
    }

    /// The window controls of Linux in a panel of their own at the top right, in the style
    /// of the top bar (`.l3win`). None if the system draws the decorations, and on macOS.
    pub(super) fn render_window_panel(t: &Theme, chrome: crate::chrome::Chrome) -> Option<Div> {
        let controls = crate::chrome::controls(t, chrome, crate::chrome::Set::All)?;
        // The caption buttons of Windows fill the panel, and its corners clip them
        // (`WindowsLibrary3d.dc.html`).
        let padding = if chrome.windows {
            0.
        } else {
            WINDOW_PANEL_PADDING
        };
        Some(
            div()
                .debug_selector(|| "library3d-window".into())
                .occlude()
                .absolute()
                .right(px(WINDOW_PANEL_RIGHT))
                .top(px(BAR_TOP))
                .h(px(BAR_HEIGHT))
                .flex()
                .items_center()
                .overflow_hidden()
                .px(px(padding))
                .rounded(px(10.))
                .bg(c(t.colors.panel))
                .shadow(shadows(t.shadow.pop))
                .child(controls),
        )
    }

    /// A key cap of the card of the controls (`.kc`).
    fn key_cap(t: &Theme, text: &str, small: bool) -> Div {
        let colors = &t.colors;
        let size = if small { 20. } else { 26. };
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .min_w(px(size))
            .h(px(size))
            .px(px(if small { 5. } else { 7. }))
            .rounded(px(6.))
            .border_1()
            .border_b_2()
            .border_color(c(colors.ctrl_line))
            .bg(c(colors.ctrl))
            .text_size(px(if small { 11. } else { 12. }))
            .font_weight(FontWeight(600.))
            .text_color(c(colors.ink))
            .child(text.to_owned())
    }

    /// A card in the middle (`.mid`), on the panel with the shadow of a sheet.
    pub(super) fn card_frame(t: &Theme, id: &'static str, width: f32) -> gpui::Stateful<Div> {
        div()
            .id(id)
            .debug_selector(move || id.into())
            .occlude()
            .w(px(width))
            .pt(px(22.))
            .px(px(24.))
            .pb(px(18.))
            .flex()
            .flex_col()
            .rounded(px(14.))
            .bg(c(t.colors.panel))
            .shadow(shadows(t.shadow.sheet))
    }

    pub(super) fn render_card(&self, t: &Theme, card: &Card, cx: &mut Context<Self>) -> Div {
        let got_it = ui::button("library3d-got-it", Kind::Primary)
            .label(ryn_text::text!("library3d-got-it"))
            .build(t)
            .debug_selector(|| "library3d-got-it".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_card(cx)));
        let body = match card {
            Card::Controls => {
                let line = |caps: Vec<Div>, text: &str| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .min_h(px(26.))
                        .children(caps)
                        .child(div().when(true, |d| d).child(text.to_owned()))
                };
                let walk = ["W", "A", "S", "D"]
                    .iter()
                    .map(|k| Self::key_cap(t, k, false))
                    .collect::<Vec<_>>();
                Self::card_frame(t, "library3d-controls", 400.)
                    .gap(px(16.))
                    .child(ui::h2(t, state::controls_title()))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(11.))
                            .child(line(walk, state::controls_walk()).child(div()))
                            .child(line(vec![], state::controls_look()))
                            .child(line(vec![], state::controls_take()))
                            .child(line(
                                vec![Self::key_cap(t, "/", false)],
                                state::controls_search(),
                            )),
                    )
                    .child(ui::sm(t).child(state::controls_note()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .pt(px(4.))
                            .child(
                                ui::sm(t)
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .child(state::controls_again().0)
                                    .child(Self::key_cap(t, "?", true))
                                    .child(state::controls_again().1),
                            )
                            .child(div().flex_1())
                            .child(got_it),
                    )
            }
            Card::Tier { count, message } => Self::card_frame(t, "library3d-tier-card", 420.)
                .gap(px(10.))
                .child(ui::sm(t).tnum().child(count.clone()))
                .child(
                    div()
                        .text_size(px(15.))
                        .line_height(px(23.))
                        .child(message.clone()),
                )
                .child(div().flex().justify_end().pt(px(6.)).child(got_it)),
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(body)
    }

    /// A text with the part `range` on the yellow mark (`u`).
    fn marked(t: &Theme, text: &str, range: Option<std::ops::Range<usize>>) -> Div {
        let Some(range) = range.filter(|r| {
            r.end <= text.len() && text.is_char_boundary(r.start) && text.is_char_boundary(r.end)
        }) else {
            return div().child(text.to_owned());
        };
        div()
            .flex()
            .child(text[..range.start].to_owned())
            .child(
                div()
                    .rounded(px(2.))
                    .bg(c(t.colors.mark_yellow))
                    .child(text[range.clone()].to_owned()),
            )
            .child(text[range.end..].to_owned())
    }

    /// The search (`.srch`): the field, the first 8 matches, and the hint.
    pub(super) fn render_search(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let colors = &t.colors;
        let focused = self.search_input.focus_handle(cx).is_focused(window);
        let query = self.search_input.read(cx).text();
        let field = ui::field(t, focused)
            .h(px(38.))
            .rounded(px(9.))
            .text_size(px(14.))
            .child(icon(Icon::Search, 14., c(colors.icon)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(c(colors.ink))
                    .child(self.search_input.clone()),
            )
            .when(!query.trim().is_empty(), |d| {
                d.child(ui::sm(t).child(state::matches_text(&self.screen.search_results)))
            });
        let rows = self.search_rows();
        let list =
            div().flex().flex_col().pt(px(6.)).pb(px(2.)).children(
                rows.into_iter().enumerate().map(|(i, row)| {
                    let on = i == self.screen.search_index;
                    let (title_mark, sub_mark) = match &row.highlight {
                        Some((Line::Title, r)) => (Some(r.clone()), None),
                        Some((Line::Sub, r)) => (None, Some(r.clone())),
                        None => (None, None),
                    };
                    div()
                        .id(("library3d-match", i))
                        .debug_selector(move || format!("library3d-match-{i}"))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(7.))
                        .cursor_pointer()
                        .when(on, |d| d.bg(c(colors.accent_wash)))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    Self::marked(t, &row.title, title_mark)
                                        .font_weight(FontWeight(500.)),
                                )
                                .child(
                                    Self::marked(t, &row.sub, sub_mark)
                                        .text_size(px(12.))
                                        .line_height(px(16.))
                                        .text_color(c(colors.ink_2)),
                                ),
                        )
                        .child(
                            div()
                                .ml_auto()
                                .whitespace_nowrap()
                                .text_size(px(12.))
                                .text_color(c(colors.ink_2))
                                .child(row.section),
                        )
                        .when(on, |d| {
                            d.child(
                                div()
                                    .ml(px(10.))
                                    .text_size(px(11.5))
                                    .text_color(c(colors.ink_2))
                                    .child(ryn_text::text!("library3d-key-return")),
                            )
                        })
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.go_to_match(Some(i), cx)
                        }))
                }),
            );
        div()
            .absolute()
            .top(px(64.))
            .left_0()
            .w_full()
            .flex()
            .justify_center()
            .child(
                div()
                    .id("library3d-search-panel")
                    .debug_selector(|| "library3d-search-panel".into())
                    .occlude()
                    .w(px(560.))
                    .p(px(6.))
                    .flex()
                    .flex_col()
                    .rounded(px(12.))
                    .bg(c(colors.panel))
                    .shadow(shadows(t.shadow.pop))
                    .on_action(
                        cx.listener(|this, _: &crate::input::Up, _, cx| this.move_search(-1, cx)),
                    )
                    .on_action(
                        cx.listener(|this, _: &crate::input::Down, _, cx| this.move_search(1, cx)),
                    )
                    .on_action(
                        cx.listener(|this, _: &crate::input::CloseMenu, window, cx| {
                            this.close_search(window, cx)
                        }),
                    )
                    .child(field)
                    .child(list)
                    .child(div().h(px(1.)).mx(px(8.)).my(px(4.)).bg(c(colors.line)))
                    .child(
                        div()
                            .px(px(10.))
                            .py(px(4.))
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(c(colors.ink_2))
                            .child(state::search_hint()),
                    ),
            )
    }

    /// The panel of the book in the hand (`.bp`).
    pub(super) fn render_panel(&self, t: &Theme, panel: Panel, cx: &mut Context<Self>) -> Div {
        let colors = &t.colors;
        let panel_name = match &panel.authors {
            Some(a) => ryn_text::text!(
                "library3d-panel-name",
                title = panel.title.as_str(),
                authors = a.as_str()
            ),
            None => panel.title.clone(),
        };
        let slot = self.screen.panel_slot;
        let book = slot.and_then(|s| self.library.as_ref().map(|l| l.book(s).id));
        let rows = panel.rows.iter().enumerate().map(|(row, (label, value))| {
            let bar = (panel.progress_row == Some(row))
                .then_some(panel.progress)
                .flatten()
                // The bar has the label of its row as its name.
                .map(|p| div().mt(px(7.)).child(ui::meter(t, p * 100., 4., *label)));
            div()
                .flex()
                .gap(px(12.))
                .child(
                    div()
                        .w(px(72.))
                        .flex_none()
                        .text_color(c(colors.ink_2))
                        .child(*label),
                )
                .child(
                    div()
                        .tnum()
                        .flex_1()
                        .min_w_0()
                        .child(value.clone())
                        .children(bar),
                )
        });
        let primary = panel.primary;
        let main = ui::button("library3d-read", Kind::Primary)
            .icon(match primary {
                PrimaryAction::Open => Icon::OpenExternal,
                _ => Icon::Play,
            })
            .label(primary.label())
            .build(t)
            .debug_selector(|| "library3d-read".into())
            .track_focus(&self.panel_focus)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.read(cx)));
        let details = ui::button("library3d-details", Kind::Normal)
            .label(ryn_text::text!("library3d-details"))
            .build(t)
            .debug_selector(|| "library3d-details".into())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(book) = book {
                    this.pointer.unlock();
                    cx.emit(Library3dEvent::Details(book));
                }
            }));
        let put_back = ui::button("library3d-put-back", Kind::Ghost)
            .size(Size::Small)
            .label(ryn_text::text!("library3d-put-back"))
            .build(t)
            .debug_selector(|| "library3d-put-back".into())
            .ml(px(-10.))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.put_back(cx)));
        div()
            .absolute()
            .top_0()
            .right(px(24.))
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .id("library3d-panel")
                    .debug_selector(|| "library3d-panel".into())
                    // A screen reader reads the panel as a dialog named by the book.
                    .a11y(gpui::A11y::labeled(gpui::Role::Dialog, panel_name))
                    .occlude()
                    .w(px(340.))
                    .pt(px(20.))
                    .px(px(22.))
                    .pb(px(16.))
                    .flex()
                    .flex_col()
                    .rounded(px(14.))
                    .bg(c(colors.panel))
                    .shadow(shadows(t.shadow.sheet))
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .font_weight(FontWeight(500.))
                            .text_color(c(colors.ink_2))
                            .child(panel.kicker.clone()),
                    )
                    .child(
                        div()
                            .mt(px(6.))
                            .face(crate::theme::HEADLINE_FACE, 24., 500.)
                            .line_height(px(30.))
                            .child(panel.title.clone()),
                    )
                    .children(panel.authors.clone().map(|a| {
                        div()
                            .mt(px(4.))
                            .text_size(px(14.5))
                            .line_height(px(20.))
                            .font_weight(FontWeight(500.))
                            .text_color(c(colors.accent_ink))
                            .child(a)
                    }))
                    .child(
                        div()
                            .mt(px(16.))
                            .flex()
                            .flex_col()
                            .gap(px(7.))
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .children(rows),
                    )
                    .child(
                        div()
                            .mt(px(18.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(main)
                            .child(details),
                    )
                    .child(
                        div()
                            .mt(px(14.))
                            .pt(px(12.))
                            .border_t_1()
                            .border_color(c(colors.line))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(put_back)
                            .child(div().flex_1())
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .line_height(px(16.))
                                    .text_color(c(colors.ink_2))
                                    .child(state::put_back_hint()),
                            ),
                    ),
            )
    }
}
