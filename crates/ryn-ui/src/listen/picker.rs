//! The voice picker of a language, as a sheet: "Change…" of Settings › Reading › Listen,
//! and "Voices…" of the voice menu and of the offer of the reader
//! (`SettingsSpeakPicker.dc.html`, `ReaderVoicePicker.dc.html`). The state is
//! `ryn_view::listen::picker::VoicePicker`.
//!
//! The sheet fits the window, and its body scrolls. Each row has the play button of its
//! sample before the name, and its download at the right: the size and Download, Stop, or
//! the trash button. The trash button asks in its row ("Remove 64 MB?") before it removes.

use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AppContext, ClickEvent, Context, Div, EventEmitter, FontWeight, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Task, Window, div, prelude::FluentBuilder, px,
};
use ryn_api::{ApiResult, Backend, SpeakSettings};
use ryn_view::download_line::DownloadLine;
use ryn_view::listen::actions as listen;
use ryn_view::listen::model::{PickerGroup, PickerRow, RowAction};
use ryn_view::listen::picker::{PickerBook, VoicePicker};
use ryn_view::listen::sample::Sample;

use crate::assets::{Icon, icon};
use crate::background;
use crate::job_notice;
use crate::sheet;
use crate::theme::Theme;
use crate::ui::{self, Kind, Size, TextStyled, c, list, list_row, row_text};
use ryn_text::text;
use ryn_view::listen::model;

/// The width of the sheet (`.pk` of the boards).
pub const WIDTH: f32 = 520.;
/// The room over the sheet in Settings (`SettingsSpeakPicker.dc.html`: `padding-top:
/// 40px`), over the reader (`ReaderVoicePicker.dc.html`: the 52 px of `.scrim`), and
/// under the sheet.
const TOP: f32 = 40.;
/// The gap between the name of a voice and its accent (`.vn`).
const NAME_GAP: f32 = 8.;
pub const READER_TOP: f32 = 52.;
const BOTTOM: f32 = 24.;
/// How often the sheet asks for the voices while a download goes on.
const POLL: Duration = Duration::from_millis(500);

/// What the sheet tells its window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerEvent {
    /// The voices changed: a choice, a download, or a removal.
    Changed,
    /// Done, or a click on the scrim.
    Closed,
}

pub struct VoicePickerSheet {
    backend: Arc<dyn Backend>,
    /// The theme of the window: the host sets it before each frame.
    pub theme: &'static Theme,
    picker: VoicePicker,
    poll: Option<Task<()>>,
    /// The focus of the voices: one tab stop, on the row of [`VoicePicker::stop`], which
    /// the arrow keys move. The sheet gives it the focus once, when the voices first show:
    /// otherwise its first control is the trash button of a group, Down does nothing, and
    /// Tab goes through a radio button, a sample, and a Download button for each voice. The
    /// handle is a tab stop also on a voice that cannot be chosen.
    focus: gpui::FocusHandle,
    focused: bool,
    /// The room over the sheet: `TOP` in Settings, [`READER_TOP`] over the reader.
    top: f32,
}

impl EventEmitter<PickerEvent> for VoicePickerSheet {}

impl VoicePickerSheet {
    /// The picker of `language`. It asks for the voices at once.
    pub fn new(
        backend: Arc<dyn Backend>,
        theme: &'static Theme,
        language: &str,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut sheet = VoicePickerSheet {
            backend,
            theme,
            picker: VoicePicker::new(language),
            poll: None,
            focus: cx.focus_handle().tab_stop(true),
            focused: false,
            top: TOP,
        };
        sheet.speak_call(cx, listen::load_speak, false);
        sheet
    }

    /// The sheet over the reader of `book`: under its top bar, and its note names the book
    /// (`ReaderVoicePicker.dc.html`).
    pub fn over_reader(mut self, book: PickerBook) -> Self {
        self.top = READER_TOP;
        self.picker.set_book(book);
        self
    }

    pub fn language(&self) -> &str {
        &self.picker.language
    }

    /// True if a voice of the language is ready.
    pub fn has_ready_voice(&self) -> bool {
        self.picker.has_ready_voice()
    }

    /// The trash button of `pack`, for the captures of the boards.
    pub fn ask_removal(&mut self, pack: &str, cx: &mut Context<Self>) {
        self.picker.ask_removal(pack);
        cx.notify();
    }

    /// Esc: a question of a row ends first, then the sheet closes.
    pub fn escape(&mut self, cx: &mut Context<Self>) {
        if self.picker.confirm_removal().is_some() {
            cx.notify();
        } else {
            self.close(cx);
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if self.picker.sample.stop() {
            self.stop_sample(cx);
        }
        self.poll = None;
        cx.emit(PickerEvent::Closed);
    }

    fn stop_sample(&mut self, cx: &mut Context<Self>) {
        background::send(&self.backend, cx, listen::stop_sample);
    }

    /// Runs `work` off the UI thread, then takes the voices that it returns. With
    /// `changed`, the window hears of it.
    fn speak_call(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<SpeakSettings> + Send + 'static,
        changed: bool,
    ) {
        background::run(&self.backend, cx, work, move |sheet, result, cx| {
            if let Ok(speak) = result {
                sheet.apply_speak(speak, cx);
            }
            if changed {
                cx.emit(PickerEvent::Changed);
            }
            cx.notify();
        })
        .detach();
    }

    fn apply_speak(&mut self, speak: SpeakSettings, cx: &mut Context<Self>) {
        let downloaded = self.picker.downloads();
        self.picker.apply_speak(speak);
        if self.picker.downloads() {
            if self.poll.is_none() {
                self.poll = Some(cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor().timer(POLL).await;
                        let alive = this.update(cx, |sheet, cx| {
                            sheet.speak_call(cx, listen::load_speak, false);
                        });
                        if alive.is_err() {
                            break;
                        }
                    }
                }));
            }
        } else {
            self.poll = None;
            if downloaded {
                // A download ended: a voice may be ready now.
                cx.emit(PickerEvent::Changed);
            }
        }
    }

    fn sample(&mut self, voice: String, cx: &mut Context<Self>) {
        match self.picker.sample.toggle(&voice) {
            Sample::Stop => self.stop_sample(cx),
            Sample::Play(played) => background::run(
                &self.backend,
                cx,
                move |backend| listen::play_sample(backend, &voice),
                move |sheet, _, cx| {
                    sheet.picker.sample.ended(&played);
                    cx.notify();
                },
            )
            .detach(),
        }
        cx.notify();
    }

    /// The download part of a row or of the head of a group: the size and Download, Stop,
    /// the trash button, or the question of the trash button. `voice` is the name of the
    /// voice of a row, `None` for a group. Its buttons are tab stops only with `tab`: the
    /// row that holds the tab stop of the voices.
    fn download_part(
        &self,
        id: &str,
        action: &RowAction,
        size: Option<&str>,
        remove_tooltip: &str,
        (voice, tab): (Option<&str>, bool),
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let part = div().flex().flex_none().items_center().gap(px(6.));
        let part_id = |what: &str| SharedString::from(format!("{id}-{what}"));
        match action {
            RowAction::Download(pack, label) => {
                let pack = pack.clone();
                // A screen reader hears which voice the button gets and its size:
                // "Download" alone does not say its voice.
                let spoken = match (voice, size) {
                    (Some(voice), _) if *label == text!("listen-try-again") => {
                        Some(text!("listen-picker-try-again-voice-spoken", voice = voice))
                    }
                    (Some(voice), Some(size)) => Some(text!(
                        "listen-picker-download-voice-spoken",
                        voice = voice,
                        size = size
                    )),
                    _ => None,
                };
                // The button that says the size hides the drawn size: Orca read it as loose
                // text of the dialog.
                let said = spoken.is_some();
                part.children(size.map(|s| {
                    ui::sm(t)
                        .when(said, |d| d.a11y_hidden())
                        .child(s.to_owned())
                }))
                .child(
                    ui::small_button(part_id("download"), Kind::Normal, label)
                        .build(t)
                        .when_some(spoken, |d, spoken| {
                            d.a11y(gpui::A11y::labeled(gpui::Role::Button, spoken))
                        })
                        .when(!tab, |d| d.no_tab())
                        .min_w(px(84.))
                        .on_click(cx.listener(move |sheet, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            let pack = pack.clone();
                            sheet.speak_call(
                                cx,
                                move |backend| listen::download_pack(backend, &pack),
                                false,
                            );
                        })),
                )
            }
            RowAction::Stop(pack) => {
                let pack = pack.clone();
                part.child(
                    ui::small_button(part_id("stop"), Kind::Normal, text!("listen-picker-stop"))
                        .build(t)
                        .when(!tab, |d| d.no_tab())
                        .min_w(px(84.))
                        .on_click(cx.listener(move |sheet, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            let pack = pack.clone();
                            sheet.speak_call(
                                cx,
                                move |backend| listen::stop_pack(backend, &pack),
                                false,
                            );
                        })),
                )
            }
            RowAction::Remove(pack) if self.picker.asks_removal(pack) => part
                .child(ui::sm(t).text_color(c(t.colors.ink)).child(text!(
                    "listen-picker-remove-ask",
                    size = self.picker.pack_size(pack)
                )))
                .child(
                    ui::small_button(
                        part_id("cancel"),
                        Kind::Ghost,
                        text!("listen-picker-cancel"),
                    )
                    .build(t)
                    .when(!tab, |d| d.no_tab())
                    .on_click(cx.listener(|sheet, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        sheet.picker.cancel_removal();
                        cx.notify();
                    })),
                )
                .child(
                    ui::small_button(
                        part_id("remove"),
                        Kind::Normal,
                        text!("listen-picker-remove"),
                    )
                    .build(t)
                    .when(!tab, |d| d.no_tab())
                    .text_color(c(t.colors.negative))
                    .on_click(cx.listener(|sheet, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        if let Some(pack) = sheet.picker.confirm_removal() {
                            sheet.speak_call(
                                cx,
                                move |backend| listen::remove_pack(backend, &pack),
                                true,
                            );
                        }
                        cx.notify();
                    })),
                ),
            RowAction::Remove(pack) => {
                let pack = pack.clone();
                part.child(
                    ui::button(SharedString::from(format!("{id}-trash")), Kind::Ghost)
                        .size(Size::Small)
                        .icon(Icon::Trash)
                        .tooltip(remove_tooltip.to_owned())
                        .build(t)
                        // A screen reader hears the tooltip: without a name, the button
                        // takes the text before it, "Ready".
                        .a11y(gpui::A11y::labeled(
                            gpui::Role::Button,
                            remove_tooltip.to_owned(),
                        ))
                        .when(!tab, |d| d.no_tab())
                        .on_click(cx.listener(move |sheet, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            sheet.picker.ask_removal(&pack);
                            cx.notify();
                        })),
                )
            }
            RowAction::Change | RowAction::Nothing => part,
        }
    }

    /// The head of a group: the title and the note at the left, and the download at the
    /// right. The progress of the download goes under the note, and the right part keeps
    /// at least the width of its button. So the note keeps its width and its lines while
    /// the download goes on (`SettingsSpeakPickerDownloading.dc.html`).
    ///
    /// For a screen reader the group is a radio group whose name says its voices and its
    /// download (`PickerGroup::spoken`): the title and the note are hidden, so that Orca
    /// does not read the notes of both groups as one run when the sheet opens. `stop` is
    /// the voice whose row holds the tab stop of the voices.
    fn group(
        &self,
        g: usize,
        group: PickerGroup,
        stop: Option<&str>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let mut end = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_end()
            .gap(px(6.))
            .min_h(px(28.))
            .min_w(px(84.))
            .mr(px(9.));
        if matches!(group.action, RowAction::Remove(ref pack) if !self.picker.asks_removal(pack)) {
            end = end.child(
                ui::sm(t)
                    .a11y_hidden()
                    .text_color(c(t.colors.positive))
                    .font_weight(FontWeight(500.))
                    .child(text!("listen-picker-ready")),
            );
        }
        end = end.child(self.download_part(
            &format!("speak-group-{g}"),
            &group.action,
            None,
            &text!(
                "listen-picker-remove-group",
                quality = model::quality_key(group.quality)
            ),
            (None, true),
            cx,
        ));
        let head = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .pb(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    // `.h3`: 13.5 px semibold.
                    // The title in a row of its own, so that it is as wide as its text.
                    .child(
                        div()
                            .a11y_hidden()
                            .flex()
                            .type_style(&crate::theme::ty::H3)
                            .child(
                                div()
                                    .debug_selector(move || format!("speak-group-title-{g}"))
                                    .child(group.title),
                            ),
                    )
                    .child(ui::sm(t).tnum().a11y_hidden().child(group.note.clone()))
                    .when_some(group.line.as_ref(), |d, line| {
                        d.child(div().mt(px(4.)).child(line_element(t, line)))
                    }),
            )
            .child(end);
        let count = group.rows.len();
        let mut rows = list(t);
        for (index, row) in group.rows.into_iter().enumerate() {
            let at_stop = stop == Some(row.voice.id.as_str());
            rows = rows.child(self.row(g, (index, count), row, at_stop, window, cx));
        }
        div()
            .flex()
            .flex_col()
            .a11y(gpui::A11y::labeled(
                gpui::Role::RadioGroup,
                group.spoken.clone(),
            ))
            .child(head)
            .child(rows)
    }

    /// A choice of `voice`: it speaks the language, and its row keeps the tab stop and the
    /// focus. The focus does not go to the dialog.
    fn choose(&mut self, voice: String, cx: &mut Context<Self>) {
        self.picker.point_at(&voice);
        let language = self.picker.language.clone();
        self.speak_call(
            cx,
            move |backend| listen::choose_voice(backend, &language, Some(&voice)),
            true,
        );
        cx.notify();
    }

    /// A row of a voice: the check, the button of its sample, the name and the accent,
    /// and its download. `place` is the index of the row in its group and the count of the
    /// rows. With `at_stop` the row holds the one tab stop of the voices.
    ///
    /// For a screen reader the name and the accent are the radio button, beside the sample
    /// and the download: when the radio button held the buttons, Orca said "not selected"
    /// with each sample and Download button, and never the name of a voice that could not
    /// be chosen. The row itself is no control: a click on it chooses, for the pointer
    /// only.
    fn row(
        &self,
        g: usize,
        place: (usize, usize),
        row: PickerRow,
        at_stop: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let index = place.0;
        // The name and the accent keep their line: if the download part does not fit
        // beside them (a long question of the removal in a translation), the part moves to
        // a line of its own under them, at the right.
        let name_line = ui::text_width(
            window,
            &row.voice.name,
            t.text.body.family,
            13.5,
            if row.checked { 500. } else { 400. },
        ) + NAME_GAP
            + ui::text_width(window, &row.voice.accent, t.text.body.family, 12.5, 400.);
        let check = div()
            .w(px(16.))
            .flex_none()
            .flex()
            .justify_center()
            .when(row.checked, |d| {
                d.child(icon(Icon::Check, 14., c(t.colors.accent_ink)))
            });
        let playing = self.picker.sample.plays(&row.voice.id);
        let voice = row.voice.id.clone();
        let sample_spoken = if playing {
            text!(
                "listen-picker-stop-sample-spoken",
                voice = row.voice.name.as_str()
            )
        } else {
            text!(
                "listen-picker-play-sample-spoken",
                voice = row.voice.name.as_str()
            )
        };
        let sample = div()
            .id(SharedString::from(format!(
                "speak-voice-sample-{g}-{index}"
            )))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(28.))
            .rounded_full()
            .border_1()
            .border_color(c(t.colors.line))
            .bg(c(if playing {
                t.colors.accent_wash
            } else {
                t.colors.panel
            }))
            .cursor_pointer()
            .hover(|s| s.bg(c(t.colors.hover)))
            .a11y(gpui::A11y::labeled(gpui::Role::Button, sample_spoken))
            .when(!at_stop, |d| d.no_tab())
            .child(icon(
                if playing { Icon::Pause } else { Icon::Play },
                11.,
                c(if playing {
                    t.colors.accent_ink
                } else {
                    t.colors.icon
                }),
            ))
            .tooltip(move |_, cx| {
                cx.new(|_| {
                    ui::Tooltip(
                        if playing {
                            text!("listen-picker-stop-sample")
                        } else {
                            text!("listen-picker-play-sample")
                        }
                        .into(),
                    )
                })
                .into()
            })
            .on_click(cx.listener(move |sheet, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                sheet.sample(voice.clone(), cx);
            }));
        let name_color = if row.choosable {
            t.colors.ink
        } else {
            t.colors.ink_2
        };
        // The name and the accent share one line box of 20 px, so that their baselines
        // meet (`.vn` aligns them on the baseline). GPUI gives a text no baseline: its
        // `items_baseline` aligns the bottoms of the boxes.
        let mut text = row_text().child(
            div()
                .flex()
                .items_start()
                .gap(px(NAME_GAP))
                .line_height(px(20.))
                .child(
                    div()
                        .debug_selector(move || format!("speak-voice-name-{g}-{index}"))
                        .text_color(c(name_color))
                        .when(row.checked, |d| d.font_weight(FontWeight(500.)))
                        .a11y_hidden()
                        .child(row.voice.name.clone()),
                )
                .child(
                    ui::sm(t)
                        .a11y_hidden()
                        .debug_selector(move || format!("speak-voice-accent-{g}-{index}"))
                        .line_height(px(20.))
                        .child(row.voice.accent.clone()),
                ),
        );
        if let Some(line) = &row.line {
            text = text.child(line_element(t, line));
        }
        // The radio button: the voice and its accent, whether it has the check, whether it
        // can be chosen, and its place in its group.
        let mut radio_a11y = gpui::A11y::labeled(
            gpui::Role::RadioButton,
            text!(
                "listen-picker-voice-spoken",
                voice = row.voice.name.as_str(),
                accent = row.voice.accent.as_str()
            ),
        )
        .toggled(row.checked)
        .disabled(!row.choosable)
        .position(place.0 + 1, place.1);
        if !row.choosable {
            radio_a11y = radio_a11y.description(text!("listen-picker-voice-not-ready"));
        }
        let chosen = row.voice.id.clone();
        let radio = text
            .min_w(px(name_line.ceil()))
            .id(SharedString::from(format!("speak-voice-name-{g}-{index}")))
            .a11y(radio_a11y)
            .when(at_stop, |d| d.track_focus(&self.focus))
            .when(!at_stop, |d| d.no_tab())
            // The arrow keys move the tab stop from voice to voice, over both groups.
            .on_key_down(cx.listener(|sheet, event: &KeyDownEvent, window, cx| {
                let Some(step) = ui::choice_step(event) else {
                    return;
                };
                cx.stop_propagation();
                if sheet.picker.step(ryn_api::system::NAME, step) {
                    window.focus(&sheet.focus);
                    cx.notify();
                }
            }))
            .when(row.choosable, |d| {
                d.on_click(cx.listener(move |sheet, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    sheet.choose(chosen.clone(), cx);
                }))
            });
        let part = self.download_part(
            &format!("speak-voice-{g}-{index}"),
            &row.action,
            row.size.as_deref(),
            &text!(
                "listen-picker-remove-voice",
                voice = row.voice.name.as_str()
            ),
            (Some(row.voice.name.as_str()), at_stop),
            cx,
        );
        let clicked = row.voice.id.clone();
        div()
            .id(SharedString::from(format!("speak-voice-{g}-{index}")))
            .a11y(gpui::A11y::new(gpui::Role::GenericContainer).plain())
            .no_tab()
            .when(row.choosable, |d| {
                d.cursor_pointer()
                    .on_click(cx.listener(move |sheet, _: &ClickEvent, _, cx| {
                        sheet.choose(clicked.clone(), cx);
                    }))
            })
            .child(
                list_row(t, index == 0)
                    .flex_wrap()
                    .min_h(px(46.))
                    .py(px(6.))
                    .px(px(10.))
                    .gap(px(10.))
                    .when(row.choosable, |d| d.hover(|s| s.bg(c(t.colors.hover))))
                    .child(check)
                    .child(sample)
                    .child(radio)
                    .child(part.ml_auto()),
            )
    }
}

impl Render for VoicePickerSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let mut body = div()
            .id("speak-picker-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(22.))
            .py(px(20.))
            .px(px(24.));
        let groups = self.picker.groups(ryn_api::system::NAME);
        let stop = self.picker.stop(ryn_api::system::NAME);
        // The row of the tab stop (the voice with the check) takes the focus when the
        // voices first show.
        if !self.focused && stop.is_some() {
            self.focused = true;
            window.focus(&self.focus);
        }
        for (g, group) in groups.into_iter().enumerate() {
            body = body.child(self.group(g, group, stop.as_deref(), window, cx));
        }
        let foot = sheet::foot(t).child(div().flex_1()).child(
            ui::button("speak-picker-done", Kind::Primary)
                .label(text!("listen-picker-done"))
                .build(t)
                .debug_selector(|| "speak-picker-done".into())
                .on_click(cx.listener(|sheet, _: &ClickEvent, _, cx| sheet.close(cx))),
        );
        let panel = sheet::panel(
            t,
            "speak-picker",
            || "speak-picker".into(),
            sheet::width(window, WIDTH),
        )
        // A screen reader hears the title as the name of the dialog, and the note with the
        // keys of the voices as its description. The texts of the head are hidden:
        // otherwise Orca reads them in one run with the notes of the groups.
        .a11y(
            gpui::A11y::labeled(gpui::Role::Dialog, self.picker.title())
                .description(self.picker.spoken_note())
                .modal(),
        )
        .max_h(px(sheet::height(window, self.top, BOTTOM)))
        // The text of the UI, not the larger text of the reader window.
        .font_family(t.text.body.family)
        .text_size(px(13.5))
        .line_height(px(20.))
        .font_weight(FontWeight(t.text.body.weight))
        .child(sheet::head(t, self.picker.title(), self.picker.note()).a11y_hidden())
        .child(body)
        .child(foot);
        sheet::backdrop(t, "speak-picker-scrim", self.top)
            .pb(px(BOTTOM))
            .on_click(cx.listener(|sheet, _: &ClickEvent, _, cx| sheet.close(cx)))
            .child(panel)
    }
}

/// The line of a group or of a voice, with a bar of 72 px.
fn line_element(t: &Theme, line: &DownloadLine) -> Div {
    job_notice::download_line(t, line, |percent, text| {
        // The bar has the name of its line: "Natural · 40 of 92 MB".
        job_notice::progress_line(t, 72., percent, text.to_owned(), text.to_owned())
    })
}
