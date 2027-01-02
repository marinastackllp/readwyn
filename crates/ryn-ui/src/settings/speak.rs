use ryn_view::download_line::DownloadLine;
use ryn_view::listen::actions as listen;
use ryn_view::listen::model::{self, RowAction, credit_line, speak_rows};
use ryn_view::listen::sample::Sample;

use crate::listen::sample_button;
use crate::shared::open_stores;
use crate::window::view_stores::ViewStore;

use super::*;

const BAR: f32 = 120.;

fn fitted_line(t: &Theme, window: &Window, line: &DownloadLine) -> Div {
    job_notice::download_line(t, line, |percent, text| {
        job_notice::progress_line_measured(t, window, BAR, percent, text.to_owned(), text)
    })
}

const SPOKEN_CONTENT: &str =
    "x-apple.systempreferences:com.apple.preference.universalaccess?SpokenContent";

impl SettingsWindow {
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
            // Only one control says the row, as a sentence: with the text and both buttons, Orca
            // says the row three times.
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
                            this.add_speak_language(language.clone(), cx);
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
            .enumerate()
            .map(|(index, credit)| {
                let line = credit_line(credit);
                let url = line.url.clone();
                div()
                    .flex()
                    .flex_wrap()
                    .child(ui::sm(t).tnum().child(line.text))
                    .child(
                        ui::sm(t)
                            .id(("voice-licence", index))
                            .debug_selector(move || format!("voice-licence-{index}"))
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

    pub(super) fn add_speak_language(&mut self, language: String, cx: &mut Context<Self>) {
        let tried = self.begin_try(Setting::SpeakLanguage(&language));
        let closed = tried.clone();
        let store = listen::begin_add_language(&shared::open_stores(cx), language);
        let store = ViewStore::with_work(&store.clone(), Err, move |backend| {
            let stored = store.store(backend);
            stored.map(|()| listen::load_speak(backend, None))
        });
        self.store_before_quit(
            cx,
            store,
            move |view, reply, _| {
                if let Some(speak) = view.take_result(&tried, voices_not_loaded, reply.flatten()) {
                    view.state.apply_speak(speak);
                }
            },
            move |reply| after_close(&closed, voices_not_loaded, reply, |_| None),
        );
    }

    fn play_sample(&mut self, voice: String, cx: &mut Context<Self>) {
        match self.state.speak_sample.toggle(&voice) {
            Sample::Stop => self.call(
                Setting::StopSample,
                |reason| ryn_text::text!("listen-sample-not-stopped", reason = reason),
                cx,
                listen::stop_sample,
                |_, (), _| {},
            ),
            Sample::Play(run) => {
                let tried = self.begin_try(Setting::PlaySample(&voice));
                let closed = tried.clone();
                self.run_past_close(
                    cx,
                    move |backend| {
                        let played = listen::play_sample(backend, &voice);
                        Some(played.map_err(not_done(|reason| {
                            ryn_text::text!("listen-sample-not-played", reason = reason)
                        })))
                    },
                    move |view, result, _| {
                        view.state.speak_sample.ended(run);
                        view.take_result(&tried, already_said, result);
                    },
                    move |reply| after_close(&closed, already_said, reply, |()| None),
                )
            }
        }
        cx.notify();
    }

    pub(super) fn download_voices(&mut self, pack: String, cx: &mut Context<Self>) {
        let store = listen::begin_download_pack(&open_stores(cx), pack.clone());
        let store = ViewStore::with_work(&store.clone(), Err, move |backend| {
            listen::speak_after_store(backend, &store, None)?.map_err(not_done(voices_not_loaded))
        });
        self.run_store(
            Setting::VoicesDownload(&pack),
            store.of_job(),
            cx,
            |view, speak, _| view.state.apply_speak(speak),
            |_| None,
        );
    }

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
                    this.download_voices(pack.clone(), cx);
                })),
            RowAction::Stop(pack) => {
                small_button(id, Kind::Normal, ryn_text::text!("settings-speak-stop"))
                    .build(t)
                    .min_w(px(84.))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let pack = pack.clone();
                        this.call(
                            Setting::VoicesStop(&pack.clone()),
                            voices_not_loaded,
                            cx,
                            move |backend| listen::stop_pack(backend, &pack, None),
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
        self.load(
            ("speak", Self::load_speak),
            cx,
            |backend| listen::load_speak(backend, None),
            |view, speak, _| view.state.apply_speak(speak),
        );
    }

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

fn voices_not_loaded(reason: &str) -> String {
    ryn_text::text!("listen-voices-not-loaded", reason = reason)
}
