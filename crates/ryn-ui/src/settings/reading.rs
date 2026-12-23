//! Settings › Reading: the text of the reader, the pages, the page turns, the order and
//! the downloads of the dictionaries (Look up), and the voices (Speak).

use ryn_api::{PageTheme, PageTurn};

use ryn_view::settings::reading::{self as actions, DictionaryAction, TextSlider};

use super::*;

#[derive(Debug, Clone)]
pub struct DraggedDictionary {
    pub index: usize,
    pub name: String,
}

struct DictionaryGhost(String);

/// The least width of the label of the page turn menu (`Page turn`, `width: 72px` of
/// `SettingsReading.dc.html`), and the gap after it.
const TURN_LABEL: f32 = 72.;
const TURN_LABEL_GAP: f32 = 10.;

impl Render for DictionaryGhost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme::active(cx);
        div()
            .px(px(12.))
            .py(px(6.))
            .rounded(px(8.))
            .bg(c(t.colors.panel))
            .shadow(theme::shadows(t.shadow.pop))
            .text_color(c(t.colors.ink))
            .text_size(px(13.5))
            .child(self.0.clone())
    }
}

impl SettingsWindow {
    pub(super) fn render_reading(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Rows {
        let settings = self.state.reader;
        let mut rows = Rows::new(self.one_column);
        rows.add(
            t,
            ryn_text::text!("settings-reading-text"),
            None,
            self.text_controls(t, cx),
        );

        // A choice of one: the arrow keys choose the other layout.
        let mut pages = div().flex().flex_col().on_key_down(cx.listener(
            |this, event: &KeyDownEvent, _, cx| {
                let index = this.state.reader.always_one_page as usize;
                let Some(next) = ui::choice_arrow_move(event, index, 2) else {
                    return;
                };
                cx.stop_propagation();
                // The other item says no hint of the group: the hint is said as the focus
                // comes into the group. The item that the focus leaves keeps its
                // description.
                this.radio_stepped.step(index, next);
                this.set_reader(
                    ReaderSettings {
                        always_one_page: next == 1,
                        ..this.state.reader
                    },
                    cx,
                )
            },
        ));
        for (one, title, sub) in [
            (
                false,
                ryn_text::text!("settings-reading-two-pages-when-window-wide"),
                Some(ryn_text::text!("settings-reading-side-by-side-from-1000")),
            ),
            (
                true,
                ryn_text::text!("settings-reading-always-one-page"),
                None,
            ),
        ] {
            let on = settings.always_one_page == one;
            // Each item also says where the view Scroll is: only in a book, and a reader
            // looks for it here. Orca says no description of the row. The hint is said as
            // the focus comes into the group, not again on each arrow key. The first item
            // says its drawn line without the width in pixels.
            let scroll = self
                .radio_stepped
                .hints(one as usize)
                .then(|| ryn_text::text!("settings-reading-pages-scroll-spoken"));
            let own = sub.map(|_| ryn_text::text!("settings-reading-side-by-side-spoken"));
            let spoken = match (own, scroll) {
                (Some(own), Some(scroll)) => Some(sentences(own, scroll)),
                (Some(only), None) | (None, Some(only)) => Some(only.to_owned()),
                (None, None) => None,
            };
            let row = option_row_described(
                t,
                ("pages", one as usize),
                Mark::Radio {
                    on,
                    index: one as usize,
                    count: 2,
                },
                title,
                sub.map(str::to_owned),
                spoken,
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.set_reader(
                    ReaderSettings {
                        always_one_page: one,
                        ..this.state.reader
                    },
                    cx,
                )
            }));
            pages = pages.child(radio_item(row, on, &self.radio_focus[0]));
        }
        rows.add_choice(t, ryn_text::text!("settings-reading-pages"), None, pages);

        let less_motion = crate::a11y::less_motion(cx);
        let menu_open = self.menu == Some(SettingsMenu::PageTurn);
        let turn_menu = menu_open.then(|| {
            // The menu has no heading to take its name from: it says the label of its
            // button.
            let mut m = ui::menu(t, "page-turn-menu").a11y(gpui::A11y::labeled(
                gpui::Role::Menu,
                ryn_text::text!("settings-reading-animation"),
            ));
            for (index, turn) in PageTurn::ALL.into_iter().enumerate() {
                let chosen = turn == settings.page_turn;
                m = m.child(
                    chosen_item(
                        ui::menu_item(t, ("page-turn", index), turn.label(), chosen),
                        chosen,
                        &self.menu_focus,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.menu = None;
                            this.set_reader(
                                ReaderSettings {
                                    page_turn: turn,
                                    ..this.state.reader
                                },
                                cx,
                            )
                        },
                    )),
                );
            }
            m.into_any_element()
        });
        let turn_button = ui::button("page-turn-button", Kind::Normal)
            .label(settings.page_turn.label())
            .caret()
            .pressed(menu_open)
            .build(t);
        // The menu button says only the animation: the check box after it says the turn
        // with a click. With the sentence of the whole row, the reader looks for the click
        // in the menu of the animations.
        let turn_button = menu_button(
            turn_button,
            ryn_text::text!(
                "settings-reading-page-turn-spoken",
                turn = settings.page_turn.label()
            ),
            menu_open,
        )
        .on_click(
            cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(SettingsMenu::PageTurn, cx)),
        );
        // The label of the menu is 72 px wide, or as wide as its widest word: it wraps at
        // its spaces, and never inside a word ("Przewracanie" / "stron" in Polish). The note
        // of Less motion starts under the menu button.
        let turn_label_text = ryn_text::text!("settings-reading-animation");
        let turn_label = TURN_LABEL.max(crate::job_notice::widest_word(t, window, turn_label_text));
        // The row says both of its parts. The drawn list of the animations is hidden: the
        // menu button says the animation, and the list describes only half of the row.
        rows.add_described(
            t,
            ryn_text::text!("settings-reading-turning-pages"),
            ryn_text::text!("settings-reading-turning-pages-spoken").to_owned(),
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(TURN_LABEL_GAP))
                        .child(
                            ui::sm(t)
                                .debug_selector(|| "settings-turn-label".into())
                                .flex_none()
                                .w(px(turn_label))
                                .child(crate::fit::fit_text(turn_label_text, usize::MAX)),
                        )
                        .child(anchor(turn_button, turn_menu, 38.))
                        // A long list wraps beside the menu: the row ends at the column.
                        .child(
                            ui::sm(t)
                                .debug_selector(|| "settings-turn-animations".into())
                                .flex_1()
                                .min_w_0()
                                .a11y_hidden()
                                .child(ryn_text::text!(
                                    "settings-reading-slide-cover-fade-curl-flip"
                                )),
                        ),
                )
                // With Less motion, the reader turns each page with a fade, whatever the
                // animation (`SettingsReadingLessMotion.dc.html`).
                .when(less_motion, |d| {
                    d.child(
                        ui::sm(t)
                            .pl(px(turn_label + TURN_LABEL_GAP))
                            .debug_selector(|| "settings-less-motion-fades".into())
                            .child(ryn_text::text!("settings-reading-less-motion-fades")),
                    )
                })
                .child(
                    option_row(
                        t,
                        "side-click",
                        Mark::Check(settings.turn_on_side_click),
                        ryn_text::text!("settings-reading-turn-page-click-its-left"),
                        None,
                    )
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.set_reader(
                            ReaderSettings {
                                turn_on_side_click: !this.state.reader.turn_on_side_click,
                                ..this.state.reader
                            },
                            cx,
                        )
                    })),
                ),
        );

        // The drawn note is a fragment without the screen: the first dictionary says it as
        // a sentence.
        rows.add_noted(
            t,
            ryn_text::text!("settings-reading-look-up"),
            ryn_text::text!("settings-reading-first-one-that-has-word").to_owned(),
            self.dictionary_list(t, cx),
        );

        // The drawn line under Speak has no full stop, so Orca reads it into the sentence
        // after it: the note of Speak says it as a sentence, and the line is not read.
        let speak = self.speak_section(t, window, cx);
        rows.add_noted(
            t,
            ryn_text::text!("settings-reading-speak"),
            ryn_text::text!("settings-reading-one-voice-each-language").to_owned(),
            speak,
        );
        rows
    }

    fn text_controls(&mut self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let settings = self.state.reader;
        let label = |text: &str| ui::sm(t).w(px(96.)).flex_none().child(text.to_owned());
        let line = |name: &str, control: Div| {
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .child(label(name))
                .child(control.flex_1().min_w_0())
        };
        let font_open = self.menu == Some(SettingsMenu::Font);
        let font_menu = font_open.then(|| {
            let mut m = ui::menu(t, "font-menu").a11y(gpui::A11y::labeled(
                gpui::Role::Menu,
                ryn_text::text!("settings-reading-font"),
            ));
            for (index, font) in crate::fonts::choices().into_iter().enumerate() {
                let chosen = font == settings.font;
                // A screen reader says the whole name of the family: "Atkinson
                // Hyperlegible", not the short name of the menu.
                m = m.child(
                    menu_choice(
                        ui::menu_item(t, ("font", index), crate::fonts::label_of(font), chosen),
                        crate::fonts::family_of(font),
                        None,
                        chosen,
                        &self.menu_focus,
                    )
                    .font_family(crate::fonts::family_of(font))
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.menu = None;
                            this.set_reader(
                                ReaderSettings {
                                    font,
                                    ..this.state.reader
                                },
                                cx,
                            )
                        },
                    )),
                );
            }
            m.into_any_element()
        });
        let font_button = ui::button("font-button", Kind::Normal)
            .label(crate::fonts::label_of(settings.font))
            .caret()
            .pressed(font_open)
            .build(t);
        // The button says only the font: with the place of the page colour as its
        // description, the first control of Reading talks about another setting. The tab
        // Reading says where the page colour is (`Tab::spoken`).
        let font_button = menu_button(
            font_button,
            ryn_text::text!(
                "settings-reading-font-spoken",
                font = crate::fonts::family_of(settings.font)
            ),
            font_open,
        )
        .on_click(
            cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_menu(SettingsMenu::Font, cx)),
        );
        let icon_color = c(t.colors.icon);
        let serif = t.text.reader.family;
        let size = settings.size();
        div()
            .max_w(px(470.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(line(
                        ryn_text::text!("settings-reading-font"),
                        div().flex().child(anchor(font_button, font_menu, 38.)),
                    ))
                    .child(line(
                        ryn_text::text!("settings-reading-size"),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            // The two letters show the small and the large end: decoration,
                            // which a screen reader does not read.
                            .child(ui::sm(t).a11y_hidden().font_family(serif).child("A"))
                            .child(self.slider(
                                t,
                                Slider::Size,
                                self.state.text_slider_share(TextSlider::Size),
                                cx,
                            ))
                            .child(
                                div()
                                    .a11y_hidden()
                                    .font_family(serif)
                                    .text_size(px(20.))
                                    .text_color(c(t.colors.ink_2))
                                    .child("A"),
                            )
                            // The size in points, as the "Aa" panel of the reader shows it.
                            .child(
                                ui::sm(t)
                                    .tnum()
                                    .debug_selector(|| "settings-size-points".into())
                                    .flex_none()
                                    .min_w(px(40.))
                                    .flex()
                                    .justify_end()
                                    .child(ryn_text::text!(
                                        "settings-reading-points",
                                        size = size.to_string()
                                    )),
                            ),
                    ))
                    .child(line(
                        ryn_text::text!("settings-reading-line-spacing"),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(icon(Icon::Spacing, 14., icon_color))
                            .child(self.slider(
                                t,
                                Slider::Spacing,
                                self.state.text_slider_share(TextSlider::Spacing),
                                cx,
                            ))
                            .child(icon(Icon::Margins, 14., icon_color)),
                    ))
                    .child(line(
                        ryn_text::text!("settings-reading-margins"),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(icon(Icon::PageWide, 14., icon_color))
                            .child(self.slider(
                                t,
                                Slider::Margins,
                                self.state.text_slider_share(TextSlider::Margins),
                                cx,
                            ))
                            .child(icon(Icon::PageNarrow, 14., icon_color)),
                    ))
                    .child(line(
                        ryn_text::text!("settings-reading-page-colour"),
                        div().flex().child(self.page_colour_choice(t, cx)),
                    )),
            )
            // The preview shows the text as a book shows it: a picture, which a screen
            // reader does not read. Otherwise Orca reads the whole sample each time the
            // focus goes into the row Text, before the first control.
            .child(
                div()
                    .debug_selector(|| "reader-preview".into())
                    .a11y_hidden()
                    .rounded(px(12.))
                    .bg(c(t.colors.well))
                    .py(px(14.))
                    .px(px(16.))
                    .font_family(crate::fonts::family_of(settings.font))
                    .text_size(px(size))
                    .line_height(px((size * settings.line_spacing.factor()).round()))
                    .child(ryn_text::text!("settings-reading-sample")),
            )
    }

    /// The page colour (`SettingsReading.dc.html`): the five page colours of the reader
    /// (`docs/reading/reader.md`, "Page colours") as a radio group. As in the choice of Larger
    /// text, Tab reaches only the chosen colour, the arrow keys choose the colour after or
    /// before at once, the focus goes with the chosen colour, and each colour says its
    /// place first.
    fn page_colour_choice(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let now = self.state.reader.page_theme;
        let count = PageTheme::ALL.len();
        let mut choice = ui::seg_choice(t, ryn_text::text!("settings-reading-page-colour"))
            .debug_selector(|| "settings-page-colour".into())
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                let Some(step) = ui::choice_step(event) else {
                    return;
                };
                let all = PageTheme::ALL;
                let index = all
                    .iter()
                    .position(|p| *p == this.state.reader.page_theme)
                    .unwrap_or(0);
                let next = index.saturating_add_signed(step).min(count - 1);
                if let Some(&page_theme) = all.get(next) {
                    this.set_reader(
                        ReaderSettings {
                            page_theme,
                            ..this.state.reader
                        },
                        cx,
                    );
                }
                cx.stop_propagation();
            }));
        for (i, page) in PageTheme::ALL.into_iter().enumerate() {
            let on = page == now;
            let focus = self.page_colour_focus.clone();
            // Each colour says its place first, as each choice of Settings does
            // (`radio_place`): Orca says the place of a radio button only for Where Am I.
            let spoken = gpui::A11y::labeled(gpui::Role::RadioButton, page.label().to_owned())
                .toggled(on)
                .position(i + 1, count)
                .description(radio_place(i, count, None));
            choice = choice.child(
                ui::seg_option(t, ("page-colour", i), page.label(), on, i, count)
                    .a11y(spoken)
                    .when(on, |d| d.track_focus(&focus))
                    .when(!on, |d| d.no_tab())
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.set_reader(
                            ReaderSettings {
                                page_theme: page,
                                ..this.state.reader
                            },
                            cx,
                        );
                        focus.focus(window);
                    })),
            );
        }
        choice
    }

    /// The steps of `slider` for the arrow keys, its name, and its value in words, for a
    /// screen reader.
    fn slider_words(&self, slider: Slider) -> (usize, &'static str, String) {
        let reader = &self.state.reader;
        match slider {
            Slider::Size => (
                (ReaderSettings::MAX_FONT_SIZE - ReaderSettings::MIN_FONT_SIZE) as usize,
                ryn_text::text!("settings-reading-text-size-points"),
                ryn_text::text!("settings-reading-points", size = reader.size().to_string()),
            ),
            Slider::Spacing => (
                2,
                ryn_text::text!("settings-reading-line-spacing"),
                stop_words(
                    reader.line_spacing.label(),
                    self.state.text_slider_share(TextSlider::Spacing),
                    2,
                ),
            ),
            Slider::Margins => (
                2,
                ryn_text::text!("settings-reading-margins"),
                stop_words(
                    reader.margins.label(),
                    self.state.text_slider_share(TextSlider::Margins),
                    2,
                ),
            ),
            // The step in words, with the way of the scale, not a bare "slider 10".
            Slider::LookSpeed => (
                20,
                ryn_text::text!("settings-reading-look-speed"),
                look_speed_words(
                    ryn_view::library3d::state::look_speed_share(self.state.library3d.look_speed),
                    20,
                ),
            ),
        }
    }

    /// Moves `slider` `delta` steps, as an arrow key does.
    fn step_slider(&mut self, slider: Slider, share: f32, delta: i32, cx: &mut Context<Self>) {
        let (steps, _, _) = self.slider_words(slider);
        let next = ryn_view::settings::state::stepped_share(share, steps, delta);
        self.set_share(slider, next, cx);
    }

    /// A slider (`.slider`). A press or a drag sets the value. Tab reaches it, and the
    /// arrow keys, Home, and End move it.
    pub(super) fn slider(
        &self,
        t: &Theme,
        slider: Slider,
        share: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let bounds = self.slider_bounds.clone();
        let (steps, name, words) = self.slider_words(slider);
        // A screen reader says the words of the value ("Normal, 2 of 3"); Orca on Linux
        // reads them from `valuetext` (`vendor/accesskit_atspi_common/READWYN.md`), and
        // its Where Am I adds the share of the number as a percentage. The text size gives
        // its value in points, the unit of its name. The line spacing and the margins
        // give their stop from 0, so that the percentage is 0, 50, or 100: with the stops
        // 1 to 3, Orca said "150 percent" for the last stop. Look speed gives its step,
        // and its words with the way of the scale.
        let number = match slider {
            Slider::Size => gpui::A11yNumber {
                value: f64::from(self.state.reader.size()),
                min: f64::from(ReaderSettings::MIN_FONT_SIZE),
                max: f64::from(ReaderSettings::MAX_FONT_SIZE),
                step: Some(1.0),
            },
            Slider::Spacing | Slider::Margins => gpui::A11yNumber {
                value: (f64::from(share) * steps as f64).round(),
                min: 0.0,
                max: steps as f64,
                step: Some(1.0),
            },
            Slider::LookSpeed => gpui::A11yNumber {
                value: f64::from(share) * steps as f64,
                min: 0.0,
                max: steps as f64,
                step: Some(1.0),
            },
        };
        let mut a11y = gpui::A11y::labeled(gpui::Role::Slider, name).number(number);
        if !words.is_empty() {
            a11y = a11y.value(words);
        }
        // Look speed says the note of its row, which is not read as a loose text.
        if slider == Slider::LookSpeed {
            a11y = a11y.description(state::look_speed_note(ryn_api::system::MAC));
        }
        div()
            .id(("slider", slider as usize))
            .tab_control()
            .a11y(a11y)
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                let delta = match event.keystroke.key.as_str() {
                    "right" | "up" => 1,
                    "left" | "down" => -1,
                    "home" => -(steps as i32),
                    "end" => steps as i32,
                    _ => return,
                };
                cx.stop_propagation();
                this.step_slider(slider, share, delta, cx);
            }))
            .relative()
            .flex_1()
            // 24 px: the least click target (`docs/ui/accessibility.md`); the margins keep
            // the 18 px of the design.
            .h(px(24.))
            .my(px(-3.))
            .flex()
            .items_center()
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(4.))
                    .rounded(px(2.))
                    .bg(c(t.colors.ctrl_line))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .h_full()
                            .w(gpui::relative(share))
                            .rounded(px(2.))
                            .bg(c(t.colors.accent)),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top(px(3.))
                    .left(gpui::relative(share))
                    .ml(px(-9.))
                    .size(px(18.))
                    .rounded_full()
                    .bg(c(0xffffffff))
                    .border_1()
                    .border_color(c(t.colors.ctrl_line))
                    .shadow(theme::shadows(&[theme::Shadow::new(
                        0., 1., 3., 0., 0x0d101759,
                    )])),
            )
            .child(
                canvas(
                    move |b, _, _| {
                        bounds.borrow_mut().insert(slider, b);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.dragging = Some(slider);
                    this.slide(slider, f32::from(event.position.x), cx);
                }),
            )
    }

    /// Sets the value of `slider` at the pointer, `x` px from the left of the window.
    pub(super) fn slide(&mut self, slider: Slider, x: f32, cx: &mut Context<Self>) {
        let Some(bounds) = self.slider_bounds.borrow().get(&slider).copied() else {
            return;
        };
        let width = f32::from(bounds.size.width).max(1.);
        let share = (x - f32::from(bounds.origin.x)) / width;
        self.set_share(slider, share, cx);
    }

    /// Sets `slider` at the share `share` (0 to 1) of its track.
    fn set_share(&mut self, slider: Slider, share: f32, cx: &mut Context<Self>) {
        let text = match slider {
            Slider::Size => TextSlider::Size,
            Slider::Spacing => TextSlider::Spacing,
            Slider::Margins => TextSlider::Margins,
            Slider::LookSpeed => {
                self.set_look_speed(ryn_view::library3d::state::look_speed_at(share), cx);
                return;
            }
        };
        let next = self.state.slid(text, share);
        if next != self.state.reader {
            self.set_reader(next, cx);
        }
    }

    /// Stores a change of the reader settings. While they have not read, the window reads
    /// them again instead (`SettingsState::reader_read`).
    pub fn set_reader(&mut self, settings: ReaderSettings, cx: &mut Context<Self>) {
        if !self.state.reader_read {
            self.load_reading(cx);
            return;
        }
        self.note_applied();
        self.state.reader = settings;
        shared::publish(Change::Reader(settings), cx);
        self.call(
            None,
            cx,
            move |backend| actions::set_reader(backend, settings),
            |_, (), _| {},
        );
        cx.notify();
    }

    fn dictionary_list(&mut self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let now = ryn_api::Timestamp::now();
        let weak = cx.entity().downgrade();
        let mut rows = list(t);
        for (index, info) in self.state.dictionaries.iter().enumerate() {
            let name = info.name.clone();
            // Each dictionary is a group with its name, and its line is the description of
            // the group: Orca says the texts in a group when the focus goes into it, so the
            // line would run on after the note of Look up as one sentence ("First one that
            // has the word About 11 MB for offline use"). The drawn line is hidden; a line
            // of a download keeps its bar and its text.
            let (line, action) = self.state.dictionary_row(info, now);
            let spoken = (!line.is_progress()).then(|| line.text().to_owned());
            let line = job_notice::download_line(t, &line, |percent, text| {
                // The bar says what goes on, as the bar of Look Up does: "Downloading Open
                // English WordNet". The line beside it says only the bytes.
                let progress =
                    ryn_view::reader::lookup::dictionary_progress(info).unwrap_or_default();
                job_notice::progress_line(t, 120., percent, progress, text.to_owned())
            })
            .when(spoken.is_some(), |d| d.a11y_hidden());
            // The grip is the keyboard path of the drag: the up and down arrow keys move
            // the dictionary. Its id follows the dictionary, so the focus moves with it.
            let count = self.state.dictionaries.len();
            // The grip of the first dictionary is the first control of Look up: it says the
            // order of the list in a sentence, in place of the drawn note of the row.
            let moves = ryn_text::text!("settings-reading-up-down-arrow-keys-move");
            let grip_description = if index == 0 {
                sentences(
                    ryn_text::text!("settings-reading-look-up-order-spoken"),
                    moves,
                )
            } else {
                moves.to_owned()
            };
            let grip = div()
                .id(SharedString::from(format!("dictionary-grip-{name}")))
                .tab_control()
                .a11y(
                    gpui::A11y::labeled(
                        gpui::Role::Button,
                        ryn_text::text!("settings-reading-move-dictionary", name = name.as_str()),
                    )
                    .description(grip_description),
                )
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .size(px(24.))
                .ml(px(-6.))
                .mr(px(-6.))
                .rounded(px(6.))
                .child(icon(Icon::Grip, 12., c(t.colors.icon)))
                .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                    let to = match event.keystroke.key.as_str() {
                        "up" => index.checked_sub(1),
                        "down" => Some(index + 1).filter(|to| *to < count),
                        _ => return,
                    };
                    cx.stop_propagation();
                    if let Some(to) = to {
                        this.move_dictionary(index, to, cx);
                    }
                }));
            let ready_shown = matches!(action, DictionaryAction::Remove | DictionaryAction::Ready);
            let spoken = match (spoken, ready_shown) {
                (Some(line), true) => Some(ryn_text::text!(
                    "settings-reading-dictionary-ready-spoken",
                    line = line.as_str()
                )),
                (Some(line), false) => Some(line),
                (None, true) => Some(ryn_text::text!("settings-reading-ready").to_owned()),
                (None, false) => None,
            };
            let mut group = gpui::A11y::labeled(gpui::Role::Group, name.clone());
            if let Some(spoken) = spoken {
                group = group.description(spoken);
            }
            let mut row = list_row(t, index == 0)
                .a11y(group)
                .child(grip)
                .child(row_text().child(name.clone()).child(line));
            let ready = || {
                ui::sm(t)
                    .text_color(c(t.colors.positive))
                    .font_weight(FontWeight(500.))
                    .child(ryn_text::text!("settings-reading-ready"))
            };
            let id = |what: &str| SharedString::from(format!("dictionary-{what}-{index}"));
            match action {
                DictionaryAction::Remove => {
                    let (name, size) = (name.clone(), info.disk_size);
                    let spoken =
                        ryn_text::text!("settings-reading-remove-spoken", name = name.as_str());
                    row = row.child(ready()).child(
                        spoken_button(
                            small_button(
                                id("remove"),
                                Kind::Ghost,
                                ryn_text::text!("settings-reading-remove"),
                            )
                            .build(t),
                            spoken,
                            false,
                        )
                        .text_color(c(t.colors.negative))
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.ask(
                                    Confirm::RemoveDictionary {
                                        name: name.clone(),
                                        size,
                                    },
                                    cx,
                                )
                            },
                        )),
                    );
                }
                DictionaryAction::Ready => row = row.child(ready()),
                DictionaryAction::Download(label) => {
                    // "Download" alone does not say what it downloads: the button says the
                    // dictionary.
                    let spoken = if matches!(info.state, ryn_api::DictionaryState::Failed { .. }) {
                        ryn_text::text!("settings-reading-try-again-spoken", name = name.as_str())
                    } else {
                        ryn_text::text!("settings-reading-download-spoken", name = name.as_str())
                    };
                    let again = matches!(info.state, ryn_api::DictionaryState::Failed { .. });
                    let name = name.clone();
                    row = row.child(
                        spoken_button(
                            small_button(id("download"), Kind::Normal, label).build(t),
                            spoken,
                            false,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.download_dictionary(name.clone(), again, cx)
                            },
                        )),
                    );
                }
                DictionaryAction::Stop => {
                    let name = name.clone();
                    let spoken =
                        ryn_text::text!("settings-reading-stop-spoken", name = name.as_str());
                    row = row.child(
                        spoken_button(
                            small_button(
                                id("stop"),
                                Kind::Normal,
                                ryn_text::text!("settings-reading-stop"),
                            )
                            .build(t),
                            spoken,
                            false,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                let name = name.clone();
                                this.call(
                                    None,
                                    cx,
                                    move |backend| {
                                        actions::stop_dictionary_download(backend, &name)
                                    },
                                    |view, (), cx| {
                                        view.state.retry.end();
                                        view.load_dictionaries(cx)
                                    },
                                );
                            },
                        )),
                    );
                }
                DictionaryAction::Nothing => {}
            }
            let drop_target = weak.clone();
            let hover = t.colors.accent_wash;
            rows = rows.child(
                div()
                    .id(SharedString::from(format!("dictionary-{name}")))
                    .on_drag(
                        DraggedDictionary {
                            index,
                            name: name.clone(),
                        },
                        |dragged, _, _, cx| cx.new(|_| DictionaryGhost(dragged.name.clone())),
                    )
                    .drag_over::<DraggedDictionary>(move |style, _, _, _| style.bg(c(hover)))
                    .on_drop(move |dragged: &DraggedDictionary, _, cx| {
                        let from = dragged.index;
                        let _ = drop_target
                            .update(cx, |view, cx| view.move_dictionary(from, index, cx));
                    })
                    .child(row),
            );
        }
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(rows)
            .children(dictionary_credits(t, &self.state.dictionaries))
            .child(self.dictionaries_drawn.recorder(&self.scroll))
    }

    /// Downloads the dictionary `name`. After a download that failed, `again` is true: the
    /// row says "Trying again…".
    fn download_dictionary(&mut self, name: String, again: bool, cx: &mut Context<Self>) {
        let tried = name.clone();
        self.call(
            None,
            cx,
            move |backend| actions::download_dictionary(backend, &name),
            move |view, (), cx| {
                if again {
                    let state = &mut view.state;
                    let now = ryn_api::Timestamp::now();
                    state.retry.start(&tried, &state.dictionaries, now);
                }
                view.load_dictionaries(cx);
                cx.notify();
            },
        );
    }

    fn move_dictionary(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let Some(names) = self.state.begin_move_dictionary(from, to) else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| actions::move_dictionary(backend, &names),
            |view, (), cx| view.load_dictionaries(cx),
        );
        cx.notify();
    }
}

/// The credits of the ready dictionaries, under a line of their own
/// (`SettingsWordNet.dc.html`). `None` if no dictionary has one.
fn dictionary_credits(t: &Theme, dictionaries: &[ryn_api::DictionaryInfo]) -> Option<Div> {
    let credits: Vec<Div> = actions::dictionary_credits(dictionaries)
        .into_iter()
        .map(|credit| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(ui::sm(t).child(credit.text))
                .when(
                    credit.licence.is_some() || credit.notice.is_some(),
                    |links| {
                        // The licence on the web, then the licence text on this computer,
                        // which the system opens (`SettingsWordNet.dc.html`).
                        links.child(
                            div()
                                .flex()
                                .gap(px(12.))
                                .children(credit.licence.map(|(licence, url)| {
                                    ui::sm(t)
                                        .id(SharedString::from(format!("licence-{url}")))
                                        .font_weight(FontWeight(500.))
                                        .text_color(c(t.colors.accent_ink))
                                        .cursor_pointer()
                                        .child(licence)
                                        .on_click(move |_, _, cx| cx.open_url(&url))
                                }))
                                .children(credit.notice.map(|(name, path)| {
                                    ui::sm(t)
                                        .id(SharedString::from(format!(
                                            "notice-{}",
                                            path.display()
                                        )))
                                        .font_weight(FontWeight(500.))
                                        .text_color(c(t.colors.accent_ink))
                                        .cursor_pointer()
                                        .child(name)
                                        .on_click(move |_, _, cx| cx.open_with_system(&path))
                                })),
                        )
                    },
                )
        })
        .collect();
    (!credits.is_empty()).then(|| {
        div()
            .debug_selector(|| "dictionary-credits".into())
            .flex()
            .flex_col()
            .gap(px(4.))
            .mt(px(2.))
            .pt(px(12.))
            .px(px(4.))
            .border_t_1()
            .border_color(c(t.colors.line))
            .children(credits)
    })
}

/// The words of the step of the slider Look speed at `share` of its track, of `steps` + 1
/// steps, for a screen reader: the step, the count, and the way of the scale, "Step 11 of
/// 21, from slower to faster".
fn look_speed_words(share: f32, steps: usize) -> String {
    let stop = (f64::from(share) * steps as f64).round() as usize + 1;
    ryn_text::text!(
        "settings-reading-look-speed-value-spoken",
        stop = stop.to_string(),
        count = (steps + 1).to_string()
    )
}

/// The words of the stop of a slider at `share` of its track, of `steps` + 1 stops, for a
/// screen reader: the word of the stop and its place, "Normal, 2 of 3". The place says how
/// many stops the slider has and whether it is at an end.
fn stop_words(word: &str, share: f32, steps: usize) -> String {
    let stop = (f64::from(share) * steps as f64).round() as usize + 1;
    ryn_text::text!(
        "settings-reading-slider-stop-spoken",
        word = word,
        stop = stop.to_string(),
        count = (steps + 1).to_string()
    )
}
