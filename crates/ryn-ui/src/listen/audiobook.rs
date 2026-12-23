//! The audiobook of the book screen: "Create audiobook" of the "…" menu, the block under
//! the cover, and the alert of its "Remove…" (`BookAudiobook.dc.html`,
//! `BookAudiobookCreating.dc.html`, `BookAudiobookReady.dc.html`,
//! `BookAudiobookStopped.dc.html`).

use gpui::KeyDownEvent;
use ryn_api::{AudiobookState, BookId};
use ryn_text::text;
use ryn_view::book::{AudiobookApplied, BookTarget};
use ryn_view::listen::actions as listen;
use ryn_view::listen::model;
use ryn_view::listen::sample::Sample;

use crate::assets::{Icon, icon};
use crate::ui::OptionalChild;
use crate::window::prelude::*;

/// How often the book screen asks for the state of an audiobook that is being created.
const POLL: Duration = Duration::from_secs(1);

impl LibraryWindow {
    /// Asks for the audiobook of `book`. A backend without audiobooks (another Mac)
    /// leaves the state empty, and the menu has no "Create audiobook".
    pub(crate) fn load_audiobook(&mut self, book: BookId, cx: &mut Context<Self>) {
        let Some(library) = self.library() else {
            return;
        };
        self.load_audiobook_of(BookTarget { library, book }, cx);
    }

    /// Asks for the audiobook of `target`. The reply shows only while `target` is the
    /// selected book of the current library.
    fn load_audiobook_of(&mut self, target: BookTarget, cx: &mut Context<Self>) {
        let asked = target.clone();
        self.call(
            None,
            cx,
            move |backend| Ok(listen::audiobook(backend, &target.library, target.book).ok()),
            move |view, state, cx| {
                if let Some(state) = state {
                    view.audiobook_applied(asked, state, cx);
                }
            },
        );
    }

    /// Asks again for the audiobook of the book on screen: the "…" menu opens.
    pub(crate) fn refresh_audiobook(&mut self, cx: &mut Context<Self>) {
        if let Some(target) = self.state.book_target() {
            self.load_audiobook_of(target, cx);
        }
    }

    /// A reply of another book or of the library before a switch changes nothing: the
    /// screen keeps asking for the shown book if it asked.
    fn audiobook_applied(
        &mut self,
        target: BookTarget,
        state: AudiobookState,
        cx: &mut Context<Self>,
    ) {
        match self.state.apply_audiobook(&target, state) {
            AudiobookApplied::Ignored => {}
            AudiobookApplied::Stored => self.book.audiobook_poll = Task::ready(()),
            AudiobookApplied::Creating => {
                self.book.audiobook_poll = cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(POLL).await;
                    let _ = this.update(cx, |view, cx| view.load_audiobook_of(target, cx));
                });
            }
        }
    }

    /// "Create audiobook" with the voice of the book. The window follows the audiobook
    /// until it ends ([`Self::follow_audiobook`]).
    fn create_audiobook(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        let asked = target.clone();
        self.call(
            None,
            cx,
            move |backend| listen::create_audiobook(backend, &target.library, target.book),
            move |view, state, cx| view.audiobook_started(asked, state, cx),
        );
    }

    /// The reply of a start of an audiobook: the page takes it, and the window follows the
    /// audiobook while the app makes it.
    fn audiobook_started(
        &mut self,
        target: BookTarget,
        state: AudiobookState,
        cx: &mut Context<Self>,
    ) {
        let creating = matches!(state, AudiobookState::Creating { .. });
        // Over the library or Stats, no block of the page says the start: their status
        // does (`Self::book_said`).
        let said = (creating && self.state.screen != Screen::Book)
            .then(|| model::spoken_audiobook(&state))
            .flatten();
        let title = self
            .state
            .book
            .detail
            .as_ref()
            .filter(|detail| detail.row.id == target.book)
            .map(|detail| detail.row.title.clone());
        self.audiobook_applied(target.clone(), state, cx);
        if let Some(words) = said {
            self.say_on_page(words);
            cx.notify();
        }
        if creating && let Some(title) = title {
            self.follow_audiobook(target, title, cx);
        }
    }

    /// Asks for the state of an audiobook that this window started, each [`POLL`], until
    /// the app no longer makes it. The page asks only for the book that it shows, so that
    /// the end of an audiobook is said also after the page of another book replaced its
    /// page (`docs/ui/accessibility.md`, "The robots"). The task ends with the window.
    fn follow_audiobook(&mut self, target: BookTarget, title: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(POLL).await;
            let _ = this.update(cx, |view, cx| {
                let asked = target.clone();
                view.call(
                    None,
                    cx,
                    move |backend| Ok(listen::audiobook(backend, &asked.library, asked.book).ok()),
                    move |view, state, cx| view.audiobook_followed(target, title, state, cx),
                );
            });
        })
        .detach();
    }

    /// A reply of [`Self::follow_audiobook`]. While the app makes the audiobook, the window
    /// asks again. At the end, the selected book takes the state as a reply of its page:
    /// its page or the toast says the end once ([`ViewState::apply_audiobook`]). The end
    /// of another book goes to the toast with the title of the book. A failed call stops
    /// the following in silence.
    fn audiobook_followed(
        &mut self,
        target: BookTarget,
        title: String,
        state: Option<AudiobookState>,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = state else {
            return;
        };
        if matches!(state, AudiobookState::Creating { .. }) {
            self.follow_audiobook(target, title, cx);
        } else if self.state.book_target().as_ref() == Some(&target) {
            self.audiobook_applied(target, state, cx);
        } else if let Some(words) = audiobook_end_of(&title, &state) {
            self.info(words, cx);
        }
    }

    /// One of the actions of the audiobook: Create, Stop, or Remove.
    fn audiobook_action(
        &mut self,
        action: fn(
            &dyn ryn_api::Backend,
            &ryn_api::LibraryId,
            BookId,
        ) -> ryn_api::ApiResult<AudiobookState>,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        let asked = target.clone();
        self.call(
            None,
            cx,
            move |backend| action(backend, &target.library, target.book),
            move |view, state, cx| view.audiobook_applied(asked, state, cx),
        );
    }

    /// The item "Create audiobook" of the "…" menu, with the voice that reads it. A book
    /// whose state is not known (another Mac) has no item. `in_place` is true for the menu
    /// over the library or Stats: its sheet shows over that screen
    /// (`LibraryBookMenuKey.dc.html`).
    pub(crate) fn create_audiobook_item(
        &self,
        t: &Theme,
        book: BookId,
        in_place: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let state = self.state.book.audiobook_of(book)?;
        let (voice, automatic) = match state {
            AudiobookState::None {
                voice, automatic, ..
            } => (voice.as_ref(), *automatic),
            _ => (None, false),
        };
        let line = match state {
            AudiobookState::None { .. } | AudiobookState::Failed { .. } => {
                model::create_audiobook_line(voice)
            }
            other => model::audiobook_line(other).map(|(line, _)| line)?,
        };
        // A screen reader hears the line in the name of the item, the voice named as a
        // voice, and "(Automatic)" after a voice that the book did not choose, as Edit
        // details says. The screen shows the line.
        let spoken_line = match state {
            AudiobookState::None { .. } => model::spoken_create_audiobook_line(voice, automatic),
            _ => line.clone(),
        };
        let has_voice = voice.is_some();
        let idle = matches!(
            state,
            AudiobookState::None { .. } | AudiobookState::Failed { .. }
        );
        let label = model::create_audiobook_label(state);
        Some(
            ui::menu_action("create-audiobook", Icon::Headphones, label)
                .second_line(line)
                .build(t)
                .a11y(gpui::A11y::labeled(
                    gpui::Role::MenuItem,
                    model::spoken_create_audiobook_item(label, &spoken_line),
                ))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.desk.menu = None;
                    if !idle {
                        cx.notify();
                    } else if this.state.book.ask_audiobook_voice(book) {
                        // More than one ready voice: the sheet asks which one reads. Over
                        // the library or Stats, it shows over that screen, so that the menu
                        // of a book of the library does not close without a sheet
                        // (`docs/ui/accessibility.md`, "The robots").
                        this.book.voice_in_place = in_place;
                        window.focus(&this.book.alert_focus);
                        cx.notify();
                    } else if has_voice {
                        this.create_audiobook(cx);
                    } else {
                        crate::settings::open_speak(cx);
                    }
                }))
                .into_any_element(),
        )
    }

    /// The block under the cover: the audiobook that is being created, that is ready, or
    /// that stopped. `None` without an audiobook.
    pub(crate) fn render_audiobook(
        &self,
        t: &Theme,
        book: BookId,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let state = self.state.book.audiobook_of(book)?;
        let (line, share) = model::audiobook_line(state)?;
        // The muted line: "Starting…", the time left, where the audiobook plays, or that
        // the audio of a stopped run is kept.
        let detail = model::audiobook_detail(state).map(|detail| ui::sm(t).tnum().child(detail));
        let failed = matches!(state, AudiobookState::Failed { .. });
        // A live status: a screen reader hears the start once, and the end
        // (`model::spoken_audiobook`). The text of the line is not a node of its own.
        let status = model::spoken_audiobook(state).map(|words| {
            gpui::A11y::new(gpui::Role::Status)
                .label(words)
                .live(gpui::Live::Polite)
        });
        // If a word of the line does not fit beside the button of the head (Tamil
        // "நிறுத்தப்பட்டது" beside "தொடர்ந்து உருவாக்கு"), the button moves under the
        // line, and the line breaks no word (`FitText::keeps_words`).
        let head = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .min_h(px(28.))
            .child(icon(Icon::Headphones, 14., c(t.colors.icon)))
            .child(
                ui::sm(t)
                    .tnum()
                    .flex_1()
                    .text_color(c(if failed {
                        t.colors.negative
                    } else {
                        t.colors.ink
                    }))
                    .when_some(status, |d, status| d.a11y(status))
                    .child(
                        div()
                            .debug_selector(|| "audiobook-line".into())
                            .a11y_hidden()
                            // The separator dot stays on the line of the word before it:
                            // "Luisterboek wordt gemaakt ·" / "34%".
                            .child(
                                crate::fit::fit_text(
                                    ryn_api::text_units::dots_after_words(&line),
                                    usize::MAX,
                                )
                                .keeps_words(),
                            ),
                    ),
            );
        let block = div()
            .debug_selector(|| "book-audiobook".into())
            .flex()
            .flex_col()
            .pt(px(12.))
            .border_t_1()
            .border_color(c(t.colors.line));
        Some(match state {
            AudiobookState::Creating { .. } => block
                .gap(px(8.))
                .child(
                    head.child(
                        ui::button("audiobook-stop", Kind::Normal)
                            .size(Size::Small)
                            .label(text!("listen-audiobook-stop"))
                            .build(t)
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.audiobook_action(listen::stop_audiobook, cx)
                            })),
                    ),
                )
                // The bar says what goes on: "Creating audiobook · 34%".
                .child(ui::meter(t, share.unwrap_or(0.) * 100., 4., line.clone()))
                .when_some_child(detail),
            // A stopped run (`BookAudiobookStopped.dc.html`): Continue goes on from the
            // audio that is kept.
            AudiobookState::None { .. } => block
                .gap(px(4.))
                .child(
                    head.child(
                        ui::button("audiobook-continue", Kind::Normal)
                            .size(Size::Small)
                            .label(text!("listen-audiobook-continue"))
                            .build(t)
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.audiobook_action(listen::create_audiobook, cx)
                            })),
                    ),
                )
                .when_some_child(detail),
            AudiobookState::Ready { .. } => {
                block.gap(px(4.)).child(head).when_some_child(detail).child(
                    div()
                        .debug_selector(|| "audiobook-actions".into())
                        .mt(px(4.))
                        .flex()
                        // A longer translation of the two actions wraps "Remove…" under
                        // "Listen in the reader" (`BookAudiobookReady.dc.html`): the row
                        // never runs out of the cover column.
                        .flex_wrap()
                        .items_center()
                        // `margin-left: -6px` of the board: the text of the link lines up
                        // with the text above it. The margin is on the outer item, not on the
                        // button (`docs/ui/gpui.md`, "A negative margin in a box of its
                        // content's width").
                        .child(
                            div()
                                .debug_selector(|| "audiobook-listen".into())
                                .ml(px(-6.))
                                .child(
                                    ui::button("audiobook-listen", Kind::Link)
                                        .size(Size::Small)
                                        .label(text!("listen-audiobook-listen"))
                                        .build(t)
                                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                            this.session.listen_after_open = true;
                                            this.open_reader_as(false, cx);
                                        })),
                                ),
                        )
                        .child(div().flex_1())
                        // The same margin: on a line of its own, the text of "Remove…"
                        // lines up with the text above it. On the line of "Listen in the
                        // reader", the room before it takes the margin, and it keeps its
                        // place at the end.
                        .child(
                            div()
                                .debug_selector(|| "audiobook-remove".into())
                                .ml(px(-6.))
                                .child(
                                    ui::button("audiobook-remove", Kind::Ghost)
                                        .size(Size::Small)
                                        .label(text!("listen-audiobook-remove"))
                                        .build(t)
                                        .text_color(c(t.colors.negative))
                                        .on_click(cx.listener(
                                            |this, _: &ClickEvent, window, cx| {
                                                this.state.book.confirm_audiobook_removal = true;
                                                window.focus(&this.book.alert_focus);
                                                cx.notify();
                                            },
                                        )),
                                ),
                        ),
                )
            }
            _ => block.child(head),
        })
    }

    /// The alert of "Remove…" of the audiobook, over the window.
    pub(crate) fn render_audiobook_alert(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.state.book.confirm_audiobook_removal || self.state.screen != Screen::Book {
            return None;
        }
        let detail = self.state.book.detail.as_ref()?;
        let Some(AudiobookState::Ready { bytes, .. }) = self.state.book.audiobook_of(detail.row.id)
        else {
            return None;
        };
        let (title, text) =
            model::audiobook_remove_alert(&detail.row.title, *bytes, ryn_api::system::NAME);
        let remove = sheet::alert_button(
            t,
            "audiobook-alert-remove",
            Kind::Danger,
            text!("listen-audiobook-alert-remove"),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.state.book.confirm_audiobook_removal = false;
            this.audiobook_action(listen::remove_audiobook, cx);
            window.focus(&this.focus.main);
        }));
        let cancel = sheet::alert_button(
            t,
            "audiobook-alert-cancel",
            Kind::Normal,
            text!("listen-audiobook-alert-cancel"),
        )
        .on_click(
            cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_audiobook_alert(window, cx)),
        );
        Some(
            sheet::focused_alert(
                t,
                sheet::AlertText {
                    scrim: "audiobook-scrim",
                    id: "audiobook-alert",
                    title: &title,
                    text: &text,
                    buttons: vec![remove.into_any_element(), cancel.into_any_element()],
                },
                &self.book.alert_focus,
            )
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                this.cancel_audiobook_alert(window, cx)
            }))
            .into_any_element(),
        )
    }

    fn cancel_audiobook_alert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.book.confirm_audiobook_removal = false;
        window.focus(&self.focus.main);
        cx.notify();
    }
}

/// The width of the sheet "Create audiobook" (`.sheet` of `BookAudiobookVoice.dc.html`).
const VOICE_SHEET: f32 = 520.;
/// The space above the sheet.
const VOICE_SHEET_TOP: f32 = 32.;

impl LibraryWindow {
    /// The sheet "Create audiobook" (`BookAudiobookVoice.dc.html`): the ready voices of the
    /// book's language, Natural first, with the voice that the book uses now checked.
    pub(crate) fn render_audiobook_voice(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        // "Create audiobook…" of the "…" menu of the page, or of the menu of a book in the
        // library (`ViewState::acts_on_book`), or of "More actions" that the Menu key opened
        // over the library or Stats (`voice_in_place`).
        if !self.state.acts_on_book() && !self.book.voice_in_place {
            return None;
        }
        let picked = self.state.book.audiobook_voice.clone()?;
        let detail = self.state.book.detail.as_ref()?;
        let book = detail.row.id;
        let lead = format!(
            "{} · {}",
            detail.row.title,
            ryn_text::join_list(&detail.row.authors)
        );
        let Some(AudiobookState::None {
            voices,
            voice,
            kept,
            ..
        }) = self.state.book.audiobook_of(book)
        else {
            return None;
        };
        // A stopped run kept part of the audiobook in the voice of the book: the note says
        // that another voice removes it.
        let note = model::voice_sheet_note(
            kept.zip(voice.as_ref())
                .map(|(percent, voice)| (percent, voice.name.as_str())),
        );
        let voices = voices.clone();
        // The voices are one tab stop, on the voice with the check, and the arrow keys
        // choose the voice after or before it, as in a radio group: Tab does not go through
        // a radio button and a sample button for each voice to reach "Create audiobook".
        // The sheet opens with the focus on it: it is the first focus handle of the app in
        // the trap of the sheet.
        let focus = window
            .use_keyed_state("audiobook-voice-focus", cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let qualities = [
            ryn_api::VoiceQuality::Natural,
            ryn_api::VoiceQuality::Standard,
        ];
        let order: Vec<String> = qualities
            .iter()
            .flat_map(|q| voices.iter().filter(move |v| v.quality == *q))
            .map(|v| v.id.clone())
            .collect();
        let mut body = div()
            .id("audiobook-voice-body")
            .flex()
            .flex_col()
            .gap(px(20.))
            .py(px(20.))
            .px(px(24.))
            .overflow_y_scroll();
        for (g, quality) in qualities.into_iter().enumerate() {
            let group: Vec<_> = voices.iter().filter(|v| v.quality == quality).collect();
            if group.is_empty() {
                continue;
            }
            let title = quality.label();
            let count = group.len();
            let mut rows = ui::list(t);
            for (index, voice) in group.into_iter().enumerate() {
                rows = rows.child(self.audiobook_voice_row(
                    t,
                    (g, index, count),
                    voice,
                    (voice.id == picked, &focus, &order),
                    cx,
                ));
            }
            // A screen reader hears the group as a radio group with its title as its name.
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .a11y(gpui::A11y::labeled(gpui::Role::RadioGroup, title))
                    // `.gh` with `.h3` (13.5 px semibold), 8 px over the list.
                    .child(
                        div()
                            .a11y_hidden()
                            .debug_selector(move || format!("audiobook-voice-group-{g}"))
                            .flex()
                            .items_center()
                            .min_h(px(28.))
                            .mb(px(8.))
                            .child(
                                div()
                                    .debug_selector(move || format!("audiobook-voice-title-{g}"))
                                    .type_style(&crate::theme::ty::H3)
                                    .child(title),
                            ),
                    )
                    .child(rows),
            );
        }
        // The dialog says its title, then the book, the note, what the audiobook holds, the
        // keys, and the way to other voices: it says that the audiobook holds the whole
        // book. The texts of the head and of the foot are hidden: the description has their
        // words.
        let mut spoken = text!("listen-voice-sheet-spoken", book = lead.as_str());
        // The note of a stopped run says that another voice removes the audio that is kept:
        // the drawn note is hidden, so the description says it too.
        if kept.is_some() && voice.is_some() {
            spoken = ryn_text::join_sentences([spoken.as_str(), note.as_str()]);
        }
        let head = sheet::head_shell(t)
            .a11y_hidden()
            .child(ui::sm(t).min_w_0().child(crate::fit::fit_text(lead, 1)))
            .child(sheet::title(text!("listen-voice-sheet-title")).text_color(c(t.colors.ink)))
            .child(ui::sm(t).child(note));
        // The note shrinks and wraps, so that the buttons keep their room and the 24 px
        // at the right (`.sh-f`). The empty `.grow` of the board after the note adds one
        // more gap of 10 px: the empty box of 0 px gives it, so that the note wraps where
        // the board wraps it. The note is at least as wide as its widest unit: a step of
        // the path ("அமைப்புகள்\u{a0}›") never breaks inside. If the note and the buttons
        // do not fit on one row, the buttons go to a row of their own, together, at the
        // right.
        let other = text!("listen-voice-sheet-other");
        let foot = sheet::foot(t)
            .flex_wrap()
            .child(
                ui::sm(t)
                    .a11y_hidden()
                    .debug_selector(|| "audiobook-voice-other".into())
                    .flex_1()
                    .min_w(px(crate::job_notice::widest_word(t, window, other)))
                    .child(other),
            )
            .child(div().flex_none().w(px(0.)))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .ml_auto()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        ui::button("audiobook-voice-cancel", Kind::Normal)
                            .label(text!("listen-voice-sheet-cancel"))
                            .build(t)
                            .debug_selector(|| "audiobook-voice-cancel".into())
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.close_audiobook_voice(window, cx)
                            })),
                    )
                    .child(
                        ui::button("audiobook-voice-create", Kind::Primary)
                            .label(text!("listen-voice-sheet-create"))
                            .build(t)
                            .a11y(
                                gpui::A11y::labeled(
                                    gpui::Role::Button,
                                    text!("listen-voice-sheet-create"),
                                )
                                .description(text!("listen-voice-sheet-create-spoken")),
                            )
                            .debug_selector(|| "audiobook-voice-create".into())
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.create_audiobook_in_picked(book, window, cx)
                            })),
                    ),
            );
        let height = sheet::height(window, VOICE_SHEET_TOP, VOICE_SHEET_TOP);
        let width = sheet::width(window, VOICE_SHEET);
        let panel = sheet::panel(t, "audiobook-voice", || "audiobook-voice".into(), width)
            .a11y(
                gpui::A11y::labeled(gpui::Role::Dialog, text!("listen-voice-sheet-title"))
                    .description(spoken)
                    .modal(),
            )
            .max_h(px(height))
            .key_context(sheet::ALERT_CONTEXT)
            .track_focus(&self.book.alert_focus)
            .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                this.close_audiobook_voice(window, cx)
            }))
            .child(head)
            .child(body)
            .child(foot);
        Some(
            sheet::backdrop(t, "audiobook-voice-scrim", VOICE_SHEET_TOP)
                .child(panel)
                .into_any_element(),
        )
    }

    /// A voice of the sheet (`.row.vr`): the check, the name and the accent, and the play
    /// button of its sample. A click picks it. `place` is the group, the index of the row
    /// in its group, and the count of its rows. `stop` is whether the row has the check,
    /// the focus handle of the voices, and the ids of all the voices in their order.
    ///
    /// For a screen reader the name and the accent are the radio button, beside the button
    /// of the sample: if the radio button held the sample button, Orca would say "selected"
    /// or "not selected" with each sample. The row itself is no control: a click on it
    /// picks, for the pointer only.
    fn audiobook_voice_row(
        &self,
        t: &Theme,
        (g, index, count): (usize, usize, usize),
        voice: &ryn_api::VoiceOption,
        (checked, focus, order): (bool, &FocusHandle, &[String]),
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let check = div().w(px(16.)).flex_none().when(checked, |d| {
            d.child(icon(Icon::Check, 14., c(t.colors.accent)))
        });
        // The name and the accent share one line box of 20 px, so that their baselines
        // meet (`.vn` aligns them on the baseline). GPUI gives a text no baseline: its
        // `items_baseline` aligns the bottoms of the boxes.
        let name = div()
            .debug_selector(move || format!("audiobook-voice-name-{g}-{index}"))
            .when(checked, |d| d.font_weight(FontWeight(500.)))
            .child(voice.name.clone());
        let id = voice.id.clone();
        let order = order.to_vec();
        let to_voice = focus.clone();
        let accent = ui::sm(t)
            .debug_selector(move || format!("audiobook-voice-accent-{g}-{index}"))
            .line_height(px(20.))
            .child(voice.accent.clone());
        let text = ui::row_text()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .line_height(px(20.))
                    .child(name)
                    .child(accent),
            )
            .id(SharedString::from(format!(
                "audiobook-voice-name-{g}-{index}"
            )))
            // A screen reader hears the voice with its accent, whether it has the check, and
            // its place in its group, as in the voice picker.
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::RadioButton,
                    text!(
                        "listen-picker-voice-spoken",
                        voice = voice.name.as_str(),
                        accent = voice.accent.as_str()
                    ),
                )
                .toggled(checked)
                .position(index + 1, count),
            )
            .when(checked, |d| d.track_focus(focus))
            .when(!checked, |d| d.no_tab())
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                let Some(step) = ui::choice_step(event) else {
                    return;
                };
                cx.stop_propagation();
                let Some(now) = this.state.book.audiobook_voice.clone() else {
                    return;
                };
                let Some(at) = order.iter().position(|v| *v == now) else {
                    return;
                };
                let next = (at as isize + step).clamp(0, order.len() as isize - 1) as usize;
                if next != at {
                    this.state.book.pick_audiobook_voice(&order[next]);
                    window.focus(&to_voice);
                    cx.notify();
                }
            }))
            .on_click({
                let id = id.clone();
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.state.book.pick_audiobook_voice(&id);
                    cx.notify();
                })
            });
        let row = ui::list_row(t, index == 0)
            .pt(px(7.))
            .pb(px(7.))
            .pl(px(12.))
            .pr(px(10.))
            .gap(px(10.))
            .child(check)
            .child(text)
            .child(self.audiobook_sample_button(
                t,
                SharedString::from(format!("audiobook-voice-sample-{g}-{index}")),
                voice,
                checked,
                cx,
            ));
        div()
            .id(SharedString::from(format!("audiobook-voice-{g}-{index}")))
            .a11y(gpui::A11y::new(gpui::Role::GenericContainer).plain())
            .no_tab()
            .cursor_pointer()
            .hover(|s| s.bg(c(t.colors.hover)))
            .child(row)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.state.book.pick_audiobook_voice(&id);
                cx.notify();
            }))
    }

    /// The play button of a sample. While the sample plays, a click stops it. It is a tab
    /// stop only with `tab`: the row of the voice with the check.
    fn audiobook_sample_button(
        &self,
        t: &Theme,
        id: SharedString,
        option: &ryn_api::VoiceOption,
        tab: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let voice = option.id.clone();
        let playing = self.book.audiobook_sample.plays(&voice);
        // The button says what it does and for which voice, not only the accent of its row.
        let spoken = if playing {
            text!(
                "listen-picker-stop-sample-spoken",
                voice = option.name.as_str()
            )
        } else {
            text!(
                "listen-picker-play-sample-spoken",
                voice = option.name.as_str()
            )
        };
        super::sample_button(t, id, playing)
            .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken))
            .when(!tab, |d| d.no_tab())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.play_audiobook_sample(voice.clone(), cx)
            }))
    }

    fn play_audiobook_sample(&mut self, voice: String, cx: &mut Context<Self>) {
        match self.book.audiobook_sample.toggle(&voice) {
            Sample::Stop => self.call(None, cx, listen::stop_sample, |_, (), _| {}),
            // The sample ended, or it did not play (an error): its button shows Play again
            // in both cases, as in the voice picker.
            Sample::Play(played) => self.call_result(
                None,
                cx,
                move |backend| listen::play_sample(backend, &voice),
                move |view, result, _| {
                    view.book.audiobook_sample.ended(&played);
                    if let Err(error) = result {
                        view.state.notices.error(error.message);
                    }
                },
            ),
        }
        cx.notify();
    }

    pub(crate) fn stop_audiobook_sample(&mut self, cx: &mut Context<Self>) {
        if self.book.audiobook_sample.stop() {
            self.call(None, cx, listen::stop_sample, |_, (), _| {});
        }
        cx.notify();
    }

    fn close_audiobook_voice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.book.close_audiobook_voice();
        self.stop_audiobook_sample(cx);
        self.audiobook_voice_closed(window, cx);
    }

    /// The sheet "Create audiobook" closed: the window takes the focus back. Over the
    /// library or Stats, the book of the menu takes it, as after Escape on the menu.
    fn audiobook_voice_closed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus.main);
        if std::mem::take(&mut self.book.voice_in_place) {
            self.focus_book_of_menu(true, cx);
        }
        cx.notify();
    }

    /// "Create audiobook" of the sheet: the picked voice becomes the voice of the book if
    /// it is another one, then the audiobook starts.
    fn create_audiobook_in_picked(
        &mut self,
        book: BookId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(voice) = self.state.book.take_audiobook_voice(book) else {
            return;
        };
        self.stop_audiobook_sample(cx);
        self.audiobook_voice_closed(window, cx);
        let Some(shown) = self.state.book_target() else {
            return;
        };
        let target = BookTarget {
            library: shown.library,
            book,
        };
        let asked = target.clone();
        self.call(
            None,
            cx,
            move |backend| {
                listen::create_audiobook_in(backend, &target.library, book, voice.as_deref())
            },
            move |view, state, cx| view.audiobook_started(asked, state, cx),
        );
    }
}

/// The toast at the end of the audiobook of a book that the window does
/// not show: the title of the book, and the end. `None` while the app makes it, or after
/// a stop.
fn audiobook_end_of(title: &str, state: &AudiobookState) -> Option<String> {
    match state {
        AudiobookState::Ready { bytes, .. } => Some(text!(
            "listen-audiobook-ready-of",
            title = title,
            size = ryn_api::server::size_label(*bytes)
        )),
        AudiobookState::Failed { message } => Some(text!(
            "listen-audiobook-failed-of",
            title = title,
            reason = message.as_str()
        )),
        AudiobookState::Creating { .. } | AudiobookState::None { .. } => None,
    }
}
