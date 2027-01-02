use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, AppContext, ClickEvent, Context, Div, EventEmitter, FontWeight,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Task, Window, div, prelude::FluentBuilder, px,
};
use ryn_api::{ApiResult, Backend, SpeakSettings};
use ryn_view::download_line::DownloadLine;
use ryn_view::failure::{Place, Step, Try, not_done};
use ryn_view::listen::actions as listen;
use ryn_view::listen::model::{PickerGroup, PickerRow, RowAction};
use ryn_view::listen::picker::{PickerBook, VoicePicker};
use ryn_view::listen::sample::Sample;
use ryn_view::open_stores::OpenStore;
use ryn_view::reader::source::Notice;
use ryn_view::settings::notices::{OpenTry, Setting, SettingsNotices};
use ryn_view::settings::state::ConfirmCall;

use crate::assets::{Icon, icon};
use crate::background;
use crate::job_notice;
use crate::reader::source::toast_box;
use crate::shared::{Change, open_stores, settings_notices};
use crate::sheet;
use crate::theme::Theme;
use crate::ui::{self, Kind, Size, TextStyled, c, list, list_row, row_text};
use crate::window::toast::{TOAST_MARGIN, TOAST_OVER_SHEET_TOP};
use crate::window::view_stores::{ShowsFailures, ViewStore, store_before_quit};
use ryn_text::text;
use ryn_view::listen::model;

pub const WIDTH: f32 = 520.;
const TOP: f32 = 40.;
const NAME_GAP: f32 = 8.;
pub const READER_TOP: f32 = 52.;
const BOTTOM: f32 = 24.;
const POLL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerEvent {
    Changed,
    Closed,
}

pub struct VoicePickerSheet {
    backend: Arc<dyn Backend>,
    pub theme: &'static Theme,
    picker: VoicePicker,
    poll: Option<Task<()>>,
    focus: gpui::FocusHandle,
    focused: bool,
    top: f32,
    notices: SettingsNotices,
    closed: bool,
    in_reader: bool,
}

impl EventEmitter<PickerEvent> for VoicePickerSheet {}

impl ShowsFailures for VoicePickerSheet {
    fn failures_given(&self) -> u64 {
        self.notices.given()
    }

    fn own_window(&self, cx: &App) -> Option<AnyWindowHandle> {
        let settings = crate::settings::window(cx).filter(|_| !self.in_reader);
        settings.map(AnyWindowHandle::from)
    }
}

impl VoicePickerSheet {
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
            notices: SettingsNotices::default(),
            closed: false,
            in_reader: false,
        };
        let load = Step::only("voices", Place::App).into();
        sheet.speak_call(load, cx, |backend, shown| {
            listen::load_speak(backend, Some(shown))
        });
        sheet
    }

    pub fn over_reader(mut self, book: PickerBook) -> Self {
        self.top = READER_TOP;
        self.in_reader = true;
        self.set_book(book);
        self
    }

    pub(crate) fn set_book(&mut self, book: PickerBook) {
        self.picker.set_book(book);
    }

    pub fn language(&self) -> &str {
        &self.picker.language
    }

    pub fn has_ready_voice(&self) -> bool {
        self.picker.has_ready_voice()
    }

    pub fn ask_removal(&mut self, pack: &str, cx: &mut Context<Self>) {
        self.picker.ask_removal(pack);
        cx.notify();
    }

    pub fn escape(&mut self, cx: &mut Context<Self>) {
        if self.picker.confirm_removal().is_some() {
            cx.notify();
        } else {
            self.close(cx);
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.leave();
        if self.picker.sample.stop() {
            self.stop_sample(cx);
        }
        self.poll = None;
        cx.emit(PickerEvent::Closed);
    }

    /// For a parent that drops the sheet: a frame can hold it longer.
    pub(crate) fn leave(&mut self) {
        self.closed = true;
    }

    fn stop_sample(&mut self, cx: &mut Context<Self>) {
        background::send(&self.backend, cx, listen::stop_sample);
    }

    fn speak_call(
        &mut self,
        tried: Try,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend, &str) -> ApiResult<SpeakSettings> + Send + 'static,
    ) {
        let tried = self.notices.begin(tried);
        let language = self.picker.language.clone();
        let work = move |backend: &dyn Backend| work(backend, &language);
        background::run(&self.backend, cx, work, move |sheet, result, cx| {
            sheet.apply_reply(&tried, result, cx);
        })
        .detach();
    }

    fn apply_reply(
        &mut self,
        tried: &OpenTry,
        reply: ApiResult<SpeakSettings>,
        cx: &mut Context<Self>,
    ) {
        match reply {
            Ok(speak) => {
                tried.saved();
                self.apply_speak(speak, cx)
            }
            Err(error) => {
                let error = not_done(|reason| {
                    ryn_text::text!("listen-voices-not-loaded", reason = reason)
                })(error);
                tried.refused(&error.message);
            }
        }
        cx.notify();
    }

    pub(crate) fn remove_asked_pack(&mut self, cx: &mut Context<Self>) {
        if let Some(pack) = self.picker.confirm_removal() {
            let call = ConfirmCall::RemoveVoicePack(pack.clone());
            let store = listen::begin_remove_pack(&open_stores(cx), pack);
            self.speak_store(
                Setting::Confirmed(&call).of_this_computer(),
                store,
                false,
                cx,
            );
        }
        cx.notify();
    }

    fn speak_store(
        &mut self,
        tried: Try,
        store: OpenStore<ApiResult<()>>,
        starts_job: bool,
        cx: &mut Context<Self>,
    ) {
        let of_settings = settings_notices(cx).begin(tried.clone());
        let closed = of_settings.clone();
        let of_sheet = self.notices.begin(tried.clone());
        let language = self.picker.language.clone();
        let in_reader = self.in_reader;
        let store = ViewStore::with_work(&store.clone(), Err, move |backend| {
            listen::speak_after_store(backend, &store, Some(&language))
        });
        let store = if starts_job { store.of_job() } else { store };
        store_before_quit(
            &self.backend,
            cx,
            store,
            |sheet| !sheet.closed,
            move |sheet, reply, cx| {
                if reply.is_ok() {
                    of_settings.saved();
                }
                sheet.apply_reply(&of_sheet, reply.and_then(|speak| speak), cx);
                cx.emit(PickerEvent::Changed);
            },
            move |reply| match reply {
                Ok(_) => {
                    closed.saved();
                    None
                }
                Err(error) if in_reader => Some(Change::SettingNotStored(error.message)),
                Err(error) => Some(Change::VoiceOfSettingsNotStored(tried, error.message)),
            },
        );
    }

    fn poll_speak(&mut self, cx: &mut Context<Self>) {
        let language = self.picker.language.clone();
        background::run(
            &self.backend,
            cx,
            move |backend| listen::load_speak(backend, Some(&language)),
            |sheet, result, cx| {
                if let Ok(speak) = result {
                    sheet.apply_speak(speak, cx);
                    cx.notify();
                }
            },
        )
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
                            sheet.poll_speak(cx);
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
                cx.emit(PickerEvent::Changed);
            }
        }
    }

    fn sample(&mut self, voice: String, cx: &mut Context<Self>) {
        match self.picker.sample.toggle(&voice) {
            Sample::Stop => self.stop_sample(cx),
            Sample::Play(run) => {
                let tried = Setting::PlaySample(&voice).of_this_computer();
                let tried = self.notices.begin(tried);
                background::run(
                    &self.backend,
                    cx,
                    move |backend| listen::play_sample(backend, &voice),
                    move |sheet, result, cx| {
                        sheet.picker.sample.ended(run);
                        match result.map_err(not_done(|reason| {
                            ryn_text::text!("listen-sample-not-played", reason = reason)
                        })) {
                            Ok(()) => tried.saved(),
                            Err(error) => tried.refused(&error.message),
                        }
                        cx.notify();
                    },
                )
                .detach()
            }
        }
        cx.notify();
    }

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
                            let store = listen::begin_download_pack(&open_stores(cx), pack.clone());
                            let tried = Setting::VoicesDownload(&pack).of_this_computer();
                            sheet.speak_store(tried, store, true, cx);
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
                            let tried = Setting::VoicesStop(&pack).of_this_computer();
                            sheet.speak_call(tried, cx, move |backend, shown| {
                                listen::stop_pack(backend, &pack, Some(shown))
                            });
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
                        sheet.remove_asked_pack(cx);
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
                        // Without a name, the button takes the text before it as its name: "Ready".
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

    pub(crate) fn choose(&mut self, voice: String, cx: &mut Context<Self>) {
        self.picker.point_at(&voice);
        let language = self.picker.language.clone();
        let tried = Setting::Voice(&language).of_this_computer();
        let store = listen::begin_choose_voice(&open_stores(cx), language, voice);
        self.speak_store(tried, store, false, cx);
        cx.notify();
    }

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
        // The name and the accent keep their line: a download part that does not fit beside them
        // moves under them.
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
            .children(self.notices.message().map(|failures| {
                let dismiss = cx.listener(|sheet, _: &(), window: &mut Window, cx| {
                    sheet.notices.dismiss();
                    window.focus(&sheet.focus);
                    cx.notify();
                });
                div()
                    .absolute()
                    .top(px(TOAST_OVER_SHEET_TOP))
                    .left_0()
                    .right_0()
                    .px(px(TOAST_MARGIN))
                    .flex()
                    .justify_center()
                    .child(toast_box(
                        t,
                        &Notice::failure(failures),
                        None,
                        move |window, cx| dismiss(&(), window, cx),
                    ))
            }))
    }
}

fn line_element(t: &Theme, line: &DownloadLine) -> Div {
    job_notice::download_line(t, line, |percent, text| {
        job_notice::progress_line(t, 72., percent, text.to_owned(), text.to_owned())
    })
}
