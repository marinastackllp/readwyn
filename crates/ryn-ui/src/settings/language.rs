use gpui::{
    A11y, ClickEvent, Context, FontWeight, KeyDownEvent, Live, ParentElement, Role, Styled, div,
    prelude::*, px,
};
use ryn_api::{Backend, Script, ScriptFontUse};
use ryn_view::failure::{already_said, not_done};
use ryn_view::languages::{FontAction, FontRow, LanguageRow, actions};
use ryn_view::open_stores::Touched;
use ryn_view::settings::notices::Setting;
use ryn_view::settings::state::{Confirm, ConfirmCall};

use super::loads::after_close;
use super::{Rows, SettingsWindow, list, list_row, row_text, small_button};
use crate::assets::{Icon, icon};
use crate::languages::fonts;
use crate::shared::{Change, open_stores, publish};
use crate::theme::Theme;
use crate::ui::{self, Kind, TextStyled, c};

const BAR: f32 = 72.;

impl SettingsWindow {
    pub(super) fn render_language(&mut self, t: &Theme, cx: &mut Context<Self>) -> Rows {
        let mut rows = Rows::new(self.one_column);
        let languages = self.state.languages.clone();
        let choices = languages.choices(&ryn_text::languages());
        let count = choices.len();
        let mut lst = list(t).a11y(A11y::labeled(
            Role::RadioGroup,
            ryn_text::text!("languages-choice").to_owned(),
        ));
        for (index, row) in choices.into_iter().enumerate() {
            lst = lst.child(self.language_row(t, row, index, count, cx));
        }
        let restart = languages
            .restart_shown(ryn_text::language(), &ryn_text::languages())
            .then(|| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .mt(px(10.))
                    .child(
                        ui::sm(t)
                            .flex_1()
                            .child(ryn_text::text!("languages-choice-note")),
                    )
                    .child(
                        ui::button("language-restart", Kind::Primary)
                            .label(ryn_text::text!("languages-restart").to_owned())
                            .build(t)
                            .on_click(|_: &ClickEvent, _, cx| crate::restart(cx)),
                    )
            });
        rows.add(
            t,
            ryn_text::text!("languages-choice"),
            None,
            div().flex().flex_col().child(lst).children(restart),
        );

        let mut fonts = list(t);
        for (index, row) in languages
            .font_rows(ryn_api::system::NAME)
            .into_iter()
            .enumerate()
        {
            fonts = fonts.child(self.font_row(t, row, index == 0, cx));
        }
        let spoken = languages
            .spoken()
            .map(|words| div().a11y(A11y::new(Role::Status).label(words).live(Live::Polite)));
        rows.add(
            t,
            ryn_text::text!("languages-fonts"),
            None,
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(fonts)
                .child(ui::sm(t).child(ryn_text::text!(
                    "languages-fonts-note",
                    system = ryn_api::system::NAME
                )))
                .children(spoken),
        );
        rows
    }

    fn language_row(
        &mut self,
        t: &Theme,
        row: LanguageRow,
        index: usize,
        count: usize,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        let LanguageRow {
            language,
            name,
            line,
            progress,
            chosen,
        } = row;
        let id = format!("language-{}", language.as_deref().unwrap_or("system"));
        let line = line.map(|line| match progress {
            Some(share) => {
                crate::job_notice::progress_line(t, BAR, share * 100., line.clone(), line)
            }
            None => ui::sm(t).tnum().child(line),
        });
        list_row(t, index == 0)
            .id(gpui::SharedString::from(id))
            .px(px(12.))
            .py(px(7.))
            .gap(px(10.))
            .min_h(px(38.))
            .cursor_pointer()
            .a11y(
                A11y::labeled(Role::RadioButton, name.clone())
                    .toggled(chosen)
                    .position(index + 1, count),
            )
            .child(
                div()
                    .w(px(16.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .when(chosen, |d| {
                        d.child(icon(Icon::Check, 14., c(t.colors.accent_ink)))
                    }),
            )
            .child(
                row_text()
                    .child(
                        div()
                            .when(chosen, |d| d.font_weight(FontWeight(500.)))
                            .child(name),
                    )
                    .children(line),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.choose_language(language.clone(), cx)
            }))
    }

    fn font_row(
        &mut self,
        t: &Theme,
        row: FontRow,
        first: bool,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        let script = row.script;
        let key = script.id();
        let names = div()
            .flex()
            .items_baseline()
            .gap(px(8.))
            .child(row.own_name.clone())
            .child(ui::sm(t).child(row.name));
        let (second, action): (gpui::AnyElement, gpui::AnyElement) = match row.action {
            FontAction::Download(label) => (
                ui::sm(t)
                    .tnum()
                    .child(row.in_use.clone())
                    .into_any_element(),
                small_button(
                    gpui::SharedString::from(format!("font-download-{key}")),
                    Kind::Normal,
                    &label,
                )
                .build(t)
                .min_w(px(84.))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.download_script_font(script, cx)
                }))
                .into_any_element(),
            ),
            FontAction::Progress(share, line) => (
                crate::job_notice::progress_line(t, BAR, share * 100., line.clone(), line)
                    .into_any_element(),
                small_button(
                    gpui::SharedString::from(format!("font-cancel-{key}")),
                    Kind::Normal,
                    ryn_text::text!("languages-cancel"),
                )
                .build(t)
                .min_w(px(84.))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.call(
                        Setting::FontStop(script),
                        |reason| ryn_text::text!("shared-download-not-stopped", reason = reason),
                        cx,
                        move |backend| actions::stop(backend, script),
                        |view, (), cx| view.load_languages(cx),
                    );
                }))
                .into_any_element(),
            ),
            FontAction::Failed(reason) => (
                ui::sm(t)
                    .text_color(c(t.colors.negative))
                    .child(reason)
                    .into_any_element(),
                small_button(
                    gpui::SharedString::from(format!("font-retry-{key}")),
                    Kind::Normal,
                    ryn_text::text!("languages-retry"),
                )
                .build(t)
                .min_w(px(84.))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.download_script_font(script, cx)
                }))
                .into_any_element(),
            ),
            FontAction::Downloaded { choice } => {
                let second = match choice {
                    Some(used) => self.font_choice(t, script, used, cx).into_any_element(),
                    None => ui::sm(t)
                        .tnum()
                        .child(row.in_use.clone())
                        .into_any_element(),
                };
                let remove = small_button(
                    gpui::SharedString::from(format!("font-remove-{key}")),
                    Kind::Normal,
                    ryn_text::text!("languages-remove"),
                )
                .build(t)
                .min_w(px(84.))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.remove_script_font(script, cx)
                }))
                .into_any_element();
                (second, remove)
            }
        };
        list_row(t, first)
            .debug_selector(move || format!("font-row {key}"))
            .pl(px(14.))
            .pr(px(12.))
            .py(px(10.))
            .min_h(px(58.))
            .child(row_text().child(names).child(second))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(action),
            )
    }

    fn font_choice(
        &mut self,
        t: &Theme,
        script: Script,
        used: ScriptFontUse,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        let options = [
            (
                ScriptFontUse::Readwyn,
                ryn_text::text!("languages-use-readwyn"),
            ),
            (
                ScriptFontUse::System,
                ryn_text::text!("languages-use-system"),
            ),
        ];
        let focus = self.script_font_focus.entry(script);
        let focus = focus.or_insert_with(|| cx.focus_handle()).clone();
        let chosen = options
            .iter()
            .position(|(value, _)| *value == used)
            .unwrap_or(0);
        let mut seg = ui::seg_choice(t, ryn_text::text!("languages-fonts"))
            .mt(px(6.))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                let Some(next) = ui::choice_arrow_move(event, chosen, options.len()) else {
                    return;
                };
                cx.stop_propagation();
                this.set_script_font_use(script, options[next].0, cx);
            }));
        for (index, (value, label)) in options.into_iter().enumerate() {
            let focus = focus.clone();
            seg = seg.child(
                ui::seg_option(
                    t,
                    gpui::SharedString::from(format!("font-use-{}-{index}", script.id())),
                    label,
                    used == value,
                    index,
                    options.len(),
                )
                .when(used == value, |d| d.track_focus(&focus))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.set_script_font_use(script, value, cx);
                    focus.focus(window);
                })),
            );
        }
        div().flex().child(seg)
    }

    pub(super) fn load_languages(&mut self, cx: &mut Context<Self>) {
        // A new number makes the reply of the load that runs stale.
        let asked = (!self.state.load_runs("languages")).then(|| self.state.languages.load());
        self.load(
            ("languages", Self::load_languages),
            cx,
            fonts::load,
            move |view, loaded, cx| {
                let Some(counter) = asked else { return };
                let backend = view.backend.clone();
                fonts::apply_load(&mut view.state.languages, counter, loaded, backend, cx);
            },
        );
    }

    pub(super) fn choose_language(&mut self, language: Option<String>, cx: &mut Context<Self>) {
        let request = self
            .state
            .languages
            .choose(language, &ryn_text::languages());
        cx.notify();
        let chosen = self.begin_try(Setting::Language);
        let font = request
            .download
            .map(|script| self.begin_try(Setting::FontDownload(script)));
        let closed = (chosen.clone(), font.clone());
        self.change_with_reply(
            Touched::language(),
            cx,
            move |backend| actions::choose(backend, &request),
            move |view, stored, cx| {
                if let Some(downloads) = view.take_result(&chosen, already_said, stored) {
                    publish(Change::Languages, cx);
                    if let Some(font) = font {
                        view.take_result(&font, already_said, downloads);
                    }
                }
            },
            move |stored| {
                let (chosen, font) = closed;
                let mut font_told = None;
                let told = after_close(&chosen, already_said, stored, |downloads| {
                    font_told = font
                        .and_then(|f| after_close(&f, already_said, downloads.clone(), |()| None));
                    Some(Change::Languages)
                });
                [told, font_told].into_iter().flatten()
            },
        );
    }

    pub(super) fn download_script_font(&mut self, script: Script, cx: &mut Context<Self>) {
        self.start_job(
            Setting::FontDownload(script),
            |reason| ryn_text::text!("shared-download-not-started", reason = reason),
            cx,
            move |backend| actions::download(backend, script),
            |_, (), cx| publish(Change::Languages, cx),
            |()| Some(Change::Languages),
        );
    }

    pub(super) fn set_script_font_use(
        &mut self,
        script: Script,
        used: ScriptFontUse,
        cx: &mut Context<Self>,
    ) {
        self.change(
            Setting::FontUse(script),
            Touched::script_font(script),
            None,
            cx,
            move |backend| actions::set_use(backend, script, used),
            |view, (), cx| {
                view.note_applied();
                view.load_languages(cx)
            },
        );
    }

    pub(super) fn remove_script_font(&mut self, script: Script, cx: &mut Context<Self>) {
        let question = self.state.languages.ask_remove(
            script,
            ryn_text::language(),
            &ryn_text::languages(),
            ryn_api::system::NAME,
        );
        match question {
            Some(question) => self.ask(
                Confirm::RemoveScriptFont {
                    script,
                    title: question.title,
                    message: question.message,
                },
                cx,
            ),
            None => {
                let remove = move |backend: &dyn Backend| {
                    actions::remove(backend, script).map_err(not_done(|reason| {
                        ryn_text::text!("reader-font-not-removed", reason = reason)
                    }))
                };
                let store = open_stores(cx).begin_change(Touched::script_font(script), remove);
                self.run_store(
                    Setting::Confirmed(&ConfirmCall::RemoveScriptFont(script)),
                    store,
                    cx,
                    |view, (), cx| view.load_languages(cx),
                    |()| None,
                );
            }
        }
    }
}
