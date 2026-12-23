//! Settings › Reading › Listen: a voice for each language, the downloads of voices, the
//! credits (`SettingsSpeak.dc.html`,
//! `LinuxSettingsSpeak.dc.html`). The voice picker of "Change…" is `crate::listen::picker`.

use ryn_view::download_line::DownloadLine;
use ryn_view::listen::actions as listen;
use ryn_view::listen::model::{self, RowAction, credit_line, speak_rows};
use ryn_view::listen::sample::Sample;

use crate::background;
use crate::listen::sample_button;

use super::*;

/// The bar of a download in a row (`LinuxSettingsSpeak.dc.html`, row "Dutch").
const BAR: f32 = 120.;

/// The line of a row. The bar of a download and its label shrink in proportion to their
/// widths, as the browser draws the board, beside "Voices…" and "Stop": the bar of 120 px
/// is 103 px wide on `LinuxSettingsSpeak.dc.html`. The label wraps only between words. In
/// the eighth capture check the bar kept 120 px, and the label wrapped one word earlier.
fn fitted_line(t: &Theme, window: &Window, line: &DownloadLine) -> Div {
    job_notice::download_line(t, line, |percent, text| {
        // The line is hidden from the tree: the buttons of the row say it.
        job_notice::progress_line_measured(t, window, BAR, percent, text.to_owned(), text)
    })
}

const SPOKEN_CONTENT: &str =
    "x-apple.systempreferences:com.apple.preference.universalaccess?SpokenContent";

impl SettingsWindow {
    /// The body of the row "Listen".
    pub(super) fn speak_section(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mac = ryn_api::system::MAC;
        let mut list_el = list(t);
        for (index, row) in speak_rows(&self.state.speak).into_iter().enumerate() {
            let line = fitted_line(t, window, &row.line);
            // The row is said once, as one sentence with its language ("English: Heart,
            // American, Natural."). Orca reads the line of the voice without its language,
            // and does not read the text of the row when the focus goes into Speak. One
            // button of the row says it: "Change…", which takes the focus back after the
            // voice picker, else the play button. A row without such a button is a text.
            // The drawn texts are hidden. With the text and both buttons, Orca says the row
            // three times.
            let said = row.spoken;
            let change = matches!(row.action, RowAction::Change);
            let on_sample = !change && row.sample.is_some();
            let text = row_text()
                .when(!change && !on_sample, |d| {
                    d.a11y(gpui::A11y::labeled(gpui::Role::Label, said.clone()))
                })
                .child(div().a11y_hidden().child(row.name.clone()))
                .child(div().a11y_hidden().child(line));
            let mut el = list_row(t, index == 0).child(text);
            if let Some(voice) = row.sample.clone() {
                el = el.child(self.sample_button(
                    t,
                    ("speak-sample", index),
                    voice,
                    &row.name,
                    on_sample.then(|| said.clone()),
                    cx,
                ));
            }
            let id = |what: &str| SharedString::from(format!("speak-{what}-{index}"));
            // "Voices…" of a language without a ready voice: the picker reaches every
            // voice of the language, not only the offer of the row.
            if row.voices {
                let language = row.language.clone();
                el = el.child(
                    small_button(
                        id("voices"),
                        Kind::Normal,
                        ryn_text::text!("settings-speak-voices"),
                    )
                    .build(t)
                    .debug_selector(move || format!("speak-voices-{index}"))
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.open_speak_picker(language.clone(), cx);
                        },
                    )),
                );
            }
            el = match row.action {
                RowAction::Change => {
                    let language = row.language.clone();
                    // The button says the language whose voice it changes.
                    let spoken = ryn_text::text!(
                        "settings-speak-change-spoken",
                        language = row.name.as_str()
                    );
                    el.child(
                        small_button(
                            id("change"),
                            Kind::Normal,
                            ryn_text::text!("settings-speak-change"),
                        )
                        .build(t)
                        .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken).description(said))
                        .min_w(px(84.))
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.open_speak_picker(language.clone(), cx);
                            },
                        )),
                    )
                }
                action => el.children(self.pack_button(t, id("pack"), action, cx)),
            };
            list_el = list_el.child(el);
        }
        let menu_open = self.menu == Some(SettingsMenu::SpeakLanguage);
        let others = model::other_languages(&self.state.speak);
        let language_menu = menu_open.then(|| {
            // The menu has no heading to take its name from: it says its button.
            let mut m = ui::menu(t, "speak-language-menu").a11y(gpui::A11y::labeled(
                gpui::Role::Menu,
                ryn_text::text!("settings-speak-another-language"),
            ));
            for (index, language) in others.into_iter().enumerate() {
                let name = ryn_api::language_name(&language).to_owned();
                m = m.child(
                    ui::menu_command(t, ("speak-language", index), &name).on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.menu = None;
                            let language = language.clone();
                            this.call(
                                None,
                                cx,
                                move |backend| listen::add_language(backend, &language),
                                |view, speak, _| view.state.apply_speak(speak),
                            );
                        },
                    )),
                );
            }
            m.into_any_element()
        });
        let add = small_button(
            "speak-another",
            Kind::Normal,
            ryn_text::text!("settings-speak-another-language"),
        )
        .pressed(menu_open)
        .build(t)
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.toggle_menu(SettingsMenu::SpeakLanguage, cx)
        }));
        let credits: Vec<Div> = self
            .state
            .speak
            .credits
            .iter()
            .map(|credit| {
                let line = credit_line(credit);
                let url = line.url.clone();
                div()
                    .flex()
                    .flex_wrap()
                    .child(ui::sm(t).tnum().child(line.text))
                    .child(
                        ui::sm(t)
                            .id(SharedString::from(format!(
                                "voice-licence-{}",
                                line.licence
                            )))
                            .text_color(c(t.colors.accent_ink))
                            .font_weight(FontWeight(500.))
                            .cursor_pointer()
                            .child(line.licence)
                            .on_click(move |_, _, cx| cx.open_url(&url)),
                    )
                    .child(ui::sm(t).tnum().child(line.end))
            })
            .collect();
        let note = model::speak_note(ryn_api::system::NAME);
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            // The note also says the drawn line under "Speak" as a sentence, which the row
            // does not read: without a full stop, Orca reads the line into the sentence
            // after it. The drawn note is hidden, or flat review reads it twice.
            .child(
                ui::sm(t)
                    .a11y(gpui::A11y::labeled(
                        gpui::Role::Label,
                        sentences(
                            &note,
                            ryn_text::text!("settings-reading-one-voice-each-language-spoken"),
                        ),
                    ))
                    .child(div().a11y_hidden().child(note)),
            )
            .child(list_el)
            .child(div().flex().child(anchor(add, language_menu, 30.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(ui::sm(t).child(model::words_note()))
                    // Only macOS has Spoken Content settings (`LinuxSettingsSpeak.dc.html`).
                    .when(mac, |d| {
                        d.child(
                            div().flex().ml(px(-6.)).child(
                                small_button(
                                    "spoken-content",
                                    Kind::Ghost,
                                    ryn_text::text!("settings-speak-open-spoken-content-settings"),
                                )
                                .build(t)
                                .text_color(c(t.colors.accent_ink))
                                .on_click(|_, _, cx| cx.open_url(SPOKEN_CONTENT)),
                            ),
                        )
                    }),
            )
            .when(!credits.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .pt(px(12.))
                        .border_t_1()
                        .border_color(c(t.colors.line))
                        .children(credits),
                )
            })
    }

    /// The play button of a sample (`.btn-sm.btn-plain.btn-ic`) of the voice of `language`.
    /// While the sample plays, a click stops it. `said` is the row in words, its description,
    /// if no other button of the row says it.
    fn sample_button(
        &self,
        t: &Theme,
        id: impl Into<ElementId>,
        voice: String,
        language: &str,
        said: Option<String>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let playing = self.state.speak_sample.plays(&voice);
        // The button has only an icon: its name says what it plays or stops.
        let spoken = if playing {
            ryn_text::text!("settings-speak-stop-sample", language = language)
        } else {
            ryn_text::text!("settings-speak-play-sample", language = language)
        };
        let mut a11y = gpui::A11y::labeled(gpui::Role::Button, spoken);
        if let Some(said) = said {
            a11y = a11y.description(said);
        }
        sample_button(t, id, playing).a11y(a11y).on_click(
            cx.listener(move |this, _: &ClickEvent, _, cx| this.play_sample(voice.clone(), cx)),
        )
    }

    fn play_sample(&mut self, voice: String, cx: &mut Context<Self>) {
        match self.state.speak_sample.toggle(&voice) {
            Sample::Stop => self.call(None, cx, listen::stop_sample, |_, (), _| {}),
            // The sample ended, or it did not play (an error): its button shows Play again
            // in both cases, as in the voice picker.
            Sample::Play(played) => background::run(
                &self.backend,
                cx,
                move |backend| listen::play_sample(backend, &voice),
                move |view, result, cx| {
                    view.state.speak_sample.ended(&played);
                    view.take_result(result);
                    cx.notify();
                },
            )
            .detach(),
        }
        cx.notify();
    }

    /// The button of a download of voices: Download, Try again, Stop, or Remove….
    fn pack_button(
        &self,
        t: &Theme,
        id: SharedString,
        action: RowAction,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let button = match action {
            RowAction::Download(pack, label) => small_button(id, Kind::Normal, label)
                .build(t)
                .min_w(px(84.))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let pack = pack.clone();
                    this.call(
                        None,
                        cx,
                        move |backend| listen::download_pack(backend, &pack),
                        |view, speak, _| view.state.apply_speak(speak),
                    );
                })),
            RowAction::Stop(pack) => {
                small_button(id, Kind::Normal, ryn_text::text!("settings-speak-stop"))
                    .build(t)
                    .min_w(px(84.))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let pack = pack.clone();
                        this.call(
                            None,
                            cx,
                            move |backend| listen::stop_pack(backend, &pack),
                            |view, speak, _| view.state.apply_speak(speak),
                        );
                    }))
            }
            RowAction::Remove(pack) => {
                let (name, size) = model::pack_name(&self.state.speak, &pack);
                small_button(id, Kind::Ghost, ryn_text::text!("settings-speak-remove"))
                    .build(t)
                    .text_color(c(t.colors.negative))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.ask(
                            Confirm::RemoveVoices {
                                pack: pack.clone(),
                                name: name.clone(),
                                size,
                            },
                            cx,
                        )
                    }))
            }
            RowAction::Change | RowAction::Nothing => return None,
        };
        Some(button.into_any_element())
    }

    pub(super) fn load_speak(&mut self, cx: &mut Context<Self>) {
        self.call(
            Some(("speak", Self::load_speak)),
            cx,
            listen::load_speak,
            |view, speak, _| view.state.apply_speak(speak),
        );
    }

    /// "Change…" or "Voices…": the voice picker of `language`
    /// (`SettingsSpeakPicker.dc.html`).
    pub fn open_speak_picker(
        &mut self,
        language: String,
        cx: &mut Context<Self>,
    ) -> Entity<VoicePickerSheet> {
        let backend = self.backend.clone();
        let theme = theme::active(cx);
        let sheet = cx.new(|cx| VoicePickerSheet::new(backend, theme, &language, cx));
        let subscription = cx.subscribe(&sheet, |this, _, event: &PickerEvent, cx| {
            if *event == PickerEvent::Closed {
                this.speak_picker = None;
            }
            this.load_speak(cx);
            cx.notify();
        });
        self.speak_picker = Some((sheet.clone(), subscription));
        cx.notify();
        sheet
    }
}
