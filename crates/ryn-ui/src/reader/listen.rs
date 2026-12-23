//! Listening in the reader: the Listen button of the top bar, the offer of a voice, the
//! player bar, its menus, and the sentence that is spoken (`ReaderListening.dc.html`,
//! `ReaderListenOffer.dc.html`, `ReaderListenOfferDownloading.dc.html`,
//! `ReaderListeningVoice.dc.html`, `ReaderListeningSpeed.dc.html`).

use ryn_api::{ListenControl, ListenStatus, VoiceQuality};
use ryn_text::text;

use ryn_view::download_line::DownloadLine;
use ryn_view::listen::actions as listen;
use ryn_view::listen::model::{self, SPEEDS};
use ryn_view::listen::picker::PickerBook;
use ryn_view::listen::reader::{self as reader_listen, ListenOffer};

use crate::job_notice;
use crate::listen::picker::{PickerEvent, VoicePickerSheet};

use super::bars::bar_button;
use super::*;

/// The player bar floats over the foot of the pages: its bottom is 4 px over the bottom
/// of the sheet, so the bar covers the page number and not the text (the margin under
/// the text is 56 px). The pages do not move when listening starts or stops. In the view
/// Pages a taller bar (the offer of a voice) keeps its top at the bottom of the text and
/// goes down over the foot, to the line of the footer at most. For a still taller one the
/// pages keep a room under their text as tall as it needs, so that it never covers the
/// text (`ReaderView::with_offer_room`, `ReaderView::render_player`). The bar is this far
/// over the room of the footer ([`ReaderView::bars_room`]): the gap under the sheet, and
/// 4 px.
const BAR_OVER_ROOM: f32 = ryn_view::reader::geometry::SHEET_GAP + 4.0;

/// The room of the offer of a voice keeps this margin from each side of the window
/// (`.plr-at` of `ReaderListenOffer.dc.html`).
const OFFER_SIDE: f32 = 72.;

/// How often the reader asks for the state of listening.
const POLL: Duration = Duration::from_millis(100);

/// The width of the speed chip, for "1.75×" (`.spd` of `ReaderListening.dc.html`).
const SPEED_CHIP: f32 = 72.;
/// The width of the time left, for "1 h 59 min left in chapter" and for "Back to voice"
/// with "Listen here" (`.left`).
const LEFT_SLOT: f32 = 200.;
/// The right padding of the player bar (`.plr`).
const BAR_END: f32 = 14.;
/// An action of the slot without its label: its padding, its icon, and the gap after the
/// icon (`.away .btn`).
const AWAY_ACTION: f32 = 7. + 12. + 5. + 7.;
/// The gap between the two actions of the slot (`.away`).
const AWAY_GAP: f32 = 2.;

/// The width of the slot of the time left. "Back to voice" and "Listen here" take the slot
/// while the page shows another place than the voice. As on `ReaderListeningAway.dc.html`,
/// they may run into the padding at the end of the bar. A longer pair (a translation)
/// widens the slot, in both states, so that the bar does not move when the page leaves the
/// voice.
fn left_slot(t: &Theme, window: &Window) -> f32 {
    let label = |text: &str| ui::text_width(window, text, t.text.body.family, 12.5, 500.);
    let away = 2. * AWAY_ACTION
        + AWAY_GAP
        + label(text!("reader-listen-back-to-voice"))
        + label(text!("reader-listen-here"));
    if away <= LEFT_SLOT + BAR_END {
        LEFT_SLOT
    } else {
        away.ceil()
    }
}

impl ReaderView {
    /// The bottom of the player bar over the window: [`BAR_OVER_ROOM`] over the footer, or
    /// in full screen over the ground under the sheet.
    pub(super) fn player_bottom(&self) -> f32 {
        self.bars_room().1 + BAR_OVER_ROOM
    }

    /// The lowest bottom of the offer of a voice over the bottom of the window: the top of
    /// the line of the footer, so that the offer never hides the page and the percent
    /// (`ReaderListenOffer.dc.html`). In full screen the ground has no line, and the offer
    /// stays in the window.
    fn offer_floor(&self) -> f32 {
        (self.bars_room().1 - super::bar::FOOTER_LINE_TOP).max(0.0)
    }

    /// `geometry` with the room of the offer of a voice under the text of the pages, in a
    /// window `window_height` high (`ReaderListenOffer.dc.html`). The offer takes the room
    /// from the bottom of the text to the line of the footer ([`Self::offer_floor`]). The
    /// offer is as wide as its text needs ([`OFFER_SIDE`]), so only in a narrow window is
    /// it taller than that room (a note of more lines: a translation, or the wider letters
    /// of the fonts of Windows). Then it gets more room under the text, as much as its
    /// height at its last layout needs: the pages lay out their text again over it, and
    /// the offer never covers a line. The page keeps 100 px of text at least. Without an
    /// offer, and in the view Scroll, the geometry stays as it is: the player bar fits the
    /// room of the design.
    pub(super) fn with_offer_room(&self, mut geometry: Geometry, window_height: f32) -> Geometry {
        let listen = &self.model.listen;
        if geometry.scroll || !listen.open || listen.offer.is_none() {
            return geometry;
        }
        let Some(offer) = self.paint.offer_height.get() else {
            return geometry;
        };
        let text_bottom = self.bars_room().0 + geometry.page_height - geometry.margin_bottom;
        let room = window_height - self.offer_floor() - text_bottom;
        let text = geometry.page_height - geometry.margin_top - geometry.margin_bottom;
        let more = (offer - room).ceil().min(text - 100.0).max(0.0);
        geometry.margin_bottom += more;
        geometry
    }

    /// Listen: starts listening at the place that the user reads
    /// (`ReaderModel::reading_place`), or stops it. A book that opens to listen starts
    /// before its pages are laid out.
    pub fn toggle_listen(&mut self, cx: &mut Context<Self>) {
        if self.model.listen.open {
            self.stop_listening(cx);
        } else {
            self.start_listening(cx);
        }
    }

    /// Asks again for the ready voices of the book's language: a voice downloaded in
    /// Settings while listening goes on shows in the menu of the voice chip. It asks for
    /// the voice of its own of the book and the voice of its audiobook too
    /// ([`Self::refresh_book_voices`]).
    fn refresh_voices(&mut self, cx: &mut Context<Self>) {
        let language = self.model.doc.book.language.clone().unwrap_or_default();
        self.call(
            cx,
            move |backend| backend.ready_voices(&language),
            |view, voices, cx| {
                view.model.listen.voices = voices;
                cx.notify();
            },
        );
        self.refresh_book_voices(cx);
    }

    /// Asks for the voice of its own of the book (the voice picker names it) and the voice
    /// of its audiobook (the note of the voice menu). The record of the book holds them
    /// also in private reading. A backend that cannot answer leaves both out: the footer
    /// shows no error for a note.
    fn refresh_book_voices(&mut self, cx: &mut Context<Self>) {
        let book = self
            .model
            .doc
            .source
            .library()
            .cloned()
            .map(|library| (library, self.model.doc.book.book));
        self.call(
            cx,
            move |backend| {
                Ok(
                    listen::book_voices(backend, book.as_ref().map(|(l, b)| (l, *b)))
                        .unwrap_or_default(),
                )
            },
            |view, voices, cx| {
                view.model.listen.book_voices = voices;
                cx.notify();
            },
        );
    }

    pub fn stop_listening(&mut self, cx: &mut Context<Self>) {
        self.model.listen.close();
        self.popovers.listen_menu = None;
        self.tasks.listen_poll = None;
        self.call(
            cx,
            |backend| listen::control(backend, &ListenControl::Stop),
            |_, _, _| {},
        );
        cx.notify();
    }

    fn start_listening(&mut self, cx: &mut Context<Self>) {
        let (chapter, offset) = self.model.reading_place();
        self.start_listening_at(chapter, offset, false, cx);
    }

    /// Starts listening at `offset` of `chapter`: at the word of the offset with `word`,
    /// else at the start of its sentence.
    fn start_listening_at(
        &mut self,
        chapter: u32,
        offset: u32,
        word: bool,
        cx: &mut Context<Self>,
    ) {
        self.model.listen.begin_open();
        self.model.listen.open = true;
        self.model.listen.restart_follow();
        self.model.place.kept_heard = false;
        let request = reader_listen::request(
            &self.model.doc.book,
            &self.model.doc.source,
            chapter,
            offset,
            word,
        );
        let language = request.language.clone().unwrap_or_default();
        self.call(
            cx,
            move |backend| {
                let start = listen::listen(backend, &request)?;
                let voices = backend.ready_voices(&language).unwrap_or_default();
                Ok((start, voices))
            },
            |view, (start, voices), cx| {
                view.model.listen.voices = voices;
                view.model.listen.apply_start(start);
                // A screen reader hears that listening started, and with which voice.
                if view.model.listen.offer.is_none() {
                    let words = reader_listen::spoken_start(&view.model.listen.state);
                    view.model.say(words);
                }
                view.poll_listening(cx);
                view.refresh_book_voices(cx);
            },
        );
        cx.notify();
    }

    /// Asks for the state of listening every [`POLL`] while listening goes on, or while
    /// the voice of the offer downloads.
    fn poll_listening(&mut self, cx: &mut Context<Self>) {
        self.tasks.listen_poll = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                let more = this
                    .update(cx, |view, cx| view.listen_tick(cx))
                    .unwrap_or(false);
                if !more {
                    break;
                }
            }
        }));
    }

    fn listen_tick(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.model.listen.polls() {
            return false;
        }
        if let Some(ListenOffer::Download(pack)) = &self.model.listen.offer {
            let (id, language) = (pack.id.clone(), self.model.listen.language.clone());
            self.call_quietly(
                cx,
                move |backend| {
                    let settings = backend.speak_settings(&[language])?;
                    Ok(settings.packs.into_iter().find(|p| p.id == id))
                },
                |view, pack, cx| {
                    if view.model.listen.apply_offer_pack(pack) {
                        view.model.listen.offer = None;
                        view.start_listening(cx);
                    }
                    true
                },
            );
            return true;
        }
        // A state that the backend gave before a choice of the voice menu is stale: it would
        // give the voice chip the old voice again.
        let mark = self.model.listen.poll_mark();
        self.call_quietly(cx, listen::listen_state, move |view, state, cx| {
            if !view.model.listen.poll_is_current(mark) {
                return false;
            }
            let ended = matches!(view.model.listen.state.status, ListenStatus::Ended);
            if let Some(new) = view.model.listen.apply_state(state) {
                // A screen reader hears the title of a new chapter of the voice.
                if let Some(words) = reader_listen::spoken_chapter(&view.model.doc.book, &new) {
                    view.model.say(words);
                }
                view.model.voice_read_on(&new);
                view.follow_voice(new, cx);
            }
            // And the end of the book, once.
            if !ended && matches!(view.model.listen.state.status, ListenStatus::Ended) {
                view.model.say(text!("reader-listen-ended"));
            }
            true
        });
        true
    }

    /// True if the spread shows a part of the sentence at `range` of `chapter`.
    fn shows_sentence(&self, chapter: u32, range: &std::ops::Range<u32>) -> bool {
        self.shown_pages()
            .iter()
            .any(|p| p.chapter == chapter && p.page.start < range.end && range.start < p.page.end)
    }

    /// True while the spread does not show the word that is spoken: the bar offers "Back
    /// to voice" and "Listen here" (`ReaderListeningAway.dc.html`).
    fn away_from_voice(&self) -> bool {
        if !self.model.listen.bar_shows() || self.is_turning() {
            return false;
        }
        self.model
            .listen
            .spoken_place()
            .is_some_and(|(chapter, range)| {
                !self.shows_sentence(chapter, &range) && !self.waits_for_voice(chapter, &range)
            })
    }

    /// True if the spread waits for the voice at the word `range` of `chapter`: the word is
    /// before the spread, in a sentence that goes on into the spread
    /// ([`reader_listen::waits_for_voice`]).
    fn waits_for_voice(&self, chapter: u32, range: &std::ops::Range<u32>) -> bool {
        let Some((sentence_chapter, sentence)) = self.model.listen.spoken() else {
            return false;
        };
        if sentence_chapter != chapter {
            return false;
        }
        let pages = self.shown_pages();
        let mut of_chapter = pages.iter().filter(|p| p.chapter == chapter);
        let Some(first) = of_chapter.next() else {
            return false;
        };
        let shown = of_chapter.fold(first.page.start..first.page.end, |shown, p| {
            shown.start.min(p.page.start)..shown.end.max(p.page.end)
        });
        reader_listen::waits_for_voice(range, &sentence, &shown)
    }

    /// Shows the spread of a new word that is spoken, if the reader stayed with the voice
    /// ([`reader_listen::follows`]): the next spread with a turn if the word follows the
    /// spread, else the spread of the word at once. The page turns at the first word on the
    /// next page, also in the middle of a sentence. The page does not go back to the first
    /// words of a sentence that goes on into the spread: listening starts at the start of
    /// the sentence at the top of the spread, and the page does not turn back one spread
    /// and forward again as listening starts.
    fn follow_voice(&mut self, new: reader_listen::NewPlace, cx: &mut Context<Self>) {
        if self.is_turning() {
            return;
        }
        let (chapter, range) = new.place;
        let shown = self.shows_sentence(chapter, &range);
        let previous = new
            .previous
            .map(|(chapter, range)| self.shows_sentence(chapter, &range));
        if !reader_listen::follows(shown, previous) || self.waits_for_voice(chapter, &range) {
            return;
        }
        self.model.end_heard_place();
        let pages = self.shown_pages();
        let next = pages.last().is_some_and(|p| {
            (p.chapter == chapter && range.start >= p.page.end) || p.chapter + 1 == chapter
        });
        if next && !self.scrolls() {
            self.next_page(cx);
        } else {
            self.model.read_over_kept_place(chapter, range.start);
            self.go_to(chapter, range.start, cx);
        }
    }

    /// "Back to voice": the spread of the word that is spoken. The page follows the voice
    /// again, and a kept place that the voice read ends.
    fn back_to_voice(&mut self, cx: &mut Context<Self>) {
        if let Some((chapter, range)) = self.model.listen.spoken_place() {
            self.model.listen.restart_follow();
            self.model.end_heard_place();
            self.go_to(chapter, range.start, cx);
            cx.notify();
        }
    }

    /// "Listen from this page": the voice goes to the top of the spread.
    fn listen_from_page(&mut self, cx: &mut Context<Self>) {
        let (chapter, offset) = self.model.reading_place();
        self.listen_from(chapter, offset, cx);
    }

    /// "Listen from here" of the selection popover: the voice reads from the first word
    /// of the selection.
    pub fn listen_from_selection(&mut self, cx: &mut Context<Self>) {
        let Some(range) = self.model.marks.selection.clone() else {
            return;
        };
        let chapter = self.text_chapter();
        self.close_popovers(cx);
        self.listen_from(chapter, range.start, cx);
    }

    /// "Listen from here" of the lookup popover (a press and hold on a word): the voice
    /// reads from the looked-up word.
    pub fn listen_from_lookup(&mut self, cx: &mut Context<Self>) {
        let Some(range) = self
            .model
            .marks
            .lookup
            .as_ref()
            .and_then(|popover| popover.ranges.get(popover.reading).cloned())
        else {
            return;
        };
        let chapter = self.text_chapter();
        self.close_popovers(cx);
        self.listen_from(chapter, range.start, cx);
    }

    /// The voice reads from the word at `offset` of `chapter`: a jump while listening goes
    /// on (then it plays), else a start.
    fn listen_from(&mut self, chapter: u32, offset: u32, cx: &mut Context<Self>) {
        let goes_on = self.model.listen.bar_shows()
            && !matches!(
                self.model.listen.state.status,
                ListenStatus::Off | ListenStatus::Failed(_)
            );
        if !goes_on {
            self.start_listening_at(chapter, offset, true, cx);
            return;
        }
        let Some(path) = self.model.doc.book.chapters.get(chapter as usize).cloned() else {
            return;
        };
        let paused = !self.model.listen.plays();
        self.model.listen.restart_follow();
        self.model.place.kept_heard = false;
        let place = ryn_api::ReadingPosition {
            chapter: path,
            offset,
        };
        self.popovers.listen_menu = None;
        self.call(
            cx,
            move |backend| listen::listen_from(backend, place, paused),
            |view, state, cx| {
                if let Some(new) = view.model.listen.apply_state(state) {
                    view.follow_voice(new, cx);
                }
            },
        );
        cx.notify();
    }

    fn listen_control(&mut self, control: ListenControl, cx: &mut Context<Self>) {
        self.popovers.listen_menu = None;
        if control == ListenControl::Pause {
            self.model.listen.state.status = ListenStatus::Paused;
        }
        self.call(
            cx,
            move |backend| listen::control(backend, &control),
            |view, state, cx| {
                if let Some(new) = view.model.listen.apply_state(state) {
                    view.follow_voice(new, cx);
                }
            },
        );
        cx.notify();
    }

    /// Space, the play button, and Book › Listen or Pause: pauses, or goes on. While the
    /// player bar is closed, it starts listening, as Listen of the top bar does.
    pub fn play_pause(&mut self, cx: &mut Context<Self>) {
        let control = match self.model.listen.play_pause() {
            reader_listen::PlayPause::Start => return self.start_listening(cx),
            reader_listen::PlayPause::Nothing => return,
            reader_listen::PlayPause::Pause => ListenControl::Pause,
            reader_listen::PlayPause::Resume => ListenControl::Resume,
        };
        self.listen_control(control, cx);
    }

    /// A voice of the voice menu. The state takes the voice before the menu closes: the
    /// voice chip that gets the focus back says the new voice, not the old one first.
    fn listen_in_voice(&mut self, voice: String, cx: &mut Context<Self>) {
        let sets_book = self.voice_sets_book();
        self.model.listen.choose_voice(&voice, sets_book);
        self.popovers.listen_menu = None;
        let book = self
            .model
            .doc
            .source
            .library()
            .cloned()
            .filter(|_| !self.model.doc.private)
            .map(|library| (library, self.model.doc.book.book));
        self.call(
            cx,
            move |backend| {
                Ok(listen::listen_in_voice(
                    backend,
                    book.as_ref().map(|(l, b)| (l, *b)),
                    &voice,
                ))
            },
            |view, reply, cx| {
                view.apply_voice_choice(reply);
                // The voice chip wrote the voice of its own of the book.
                view.refresh_book_voices(cx);
            },
        );
        cx.notify();
    }

    /// The reply of a choice of the voice menu, or its error in the footer.
    fn apply_voice_choice(&mut self, reply: ApiResult<ryn_api::ListenState>) {
        match reply {
            Ok(state) => {
                self.model.listen.apply_choice(state);
            }
            Err(error) => {
                self.model.listen.choice_failed();
                self.model
                    .doc
                    .notices
                    .show(ryn_view::reader::source::Notice::failure(error.message));
            }
        }
    }

    /// "Narration" of the voice menu: the book's own narration goes on from the place.
    fn listen_in_narration(&mut self, cx: &mut Context<Self>) {
        self.model.listen.choose_narration();
        self.popovers.listen_menu = None;
        let book = self
            .model
            .doc
            .source
            .library()
            .cloned()
            .filter(|_| !self.model.doc.private)
            .map(|library| (library, self.model.doc.book.book));
        self.call(
            cx,
            move |backend| {
                Ok(listen::listen_in_narration(
                    backend,
                    book.as_ref().map(|(l, b)| (l, *b)),
                ))
            },
            |view, reply, cx| {
                view.apply_voice_choice(reply);
                // The narration set the voice of the book to Automatic.
                view.refresh_book_voices(cx);
            },
        );
        cx.notify();
    }

    /// The Listen button of the top bar: pressed while listening is open.
    pub(super) fn render_listen_button(
        &self,
        labels: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let open = self.model.listen.open;
        bar_button(
            t,
            "reader-listen",
            icon(Icon::Headphones, 15., color(t.colors.ink)).into_any_element(),
            labels.then_some(text!("reader-listen")),
            Some(if open {
                text!("reader-listen-stop-tip")
            } else {
                text!("reader-listen-tip")
            }),
            open,
        )
        // A toggle: Orca says "pressed" when listening starts, and the button keeps its
        // name. Its description says what plays, in one sentence, so that the reader knows
        // that it plays the recorded narration of a book: Orca says the description each
        // time the focus passes the button. The voice chip of the player bar says that its
        // choice becomes the voice of the book.
        .a11y(
            gpui::A11y::labeled(gpui::Role::Button, text!("reader-listen"))
                .toggled(open)
                .description(text!("reader-listen-spoken-tip")),
        )
        .on_click(cx.listener(|view, _, _, cx| view.toggle_listen(cx)))
    }

    /// The word that is spoken, on `page` of `chapter`: the accent wash under it.
    pub(super) fn listen_marks(
        &self,
        chapter: u32,
        page: &layout::Page,
        measure: &dyn Measure,
    ) -> Vec<(Rect, Hsla)> {
        let Some((at, range)) = self.model.listen.spoken_word() else {
            return Vec::new();
        };
        if at != chapter || range.end <= page.start || range.start >= page.end {
            return Vec::new();
        }
        let fill = color(self.theme.colors.accent_wash);
        layout::text_rects(page, range, measure)
            .into_iter()
            .map(|rect| (rect, fill))
            .collect()
    }

    /// The player bar or the offer, under the pages.
    pub(super) fn render_player(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.model.listen.open {
            return None;
        }
        let t = self.theme;
        let panel = div()
            .id("reader-player")
            .debug_selector(|| "reader-player".into())
            // A screen reader hears the name of the bar when the focus goes into it.
            .a11y(gpui::A11y::labeled(
                gpui::Role::Toolbar,
                text!("reader-listen-player"),
            ))
            .occlude()
            .flex()
            .items_center()
            .gap(px(4.))
            .rounded(px(14.))
            .bg(color(t.colors.panel))
            .shadow(theme::shadows(t.shadow.pop))
            .text_color(color(t.colors.ink))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        let panel = match &self.model.listen.offer {
            Some(offer) => self.render_offer(panel, offer, window, cx),
            None => {
                // The bar says its chapter and its time left in its name: Orca says the
                // name each time the focus goes into the bar, and no description of a tool
                // bar.
                let spoken = reader_listen::spoken_player(
                    &self.model.doc.book,
                    &self.model.listen.state,
                    model::player_left(&self.model.listen.state).as_deref(),
                );
                self.render_bar(
                    panel.a11y(gpui::A11y::labeled(gpui::Role::Toolbar, spoken)),
                    window,
                    cx,
                )
            }
        };
        let anchor = div()
            // Space presses a control of the bar, and Escape gives the focus to the page
            // (`BAR_CONTEXT`).
            .key_context(BAR_CONTEXT)
            .absolute()
            .left_0()
            .right_0()
            .flex()
            .flex_col()
            .items_center();
        // In the view Pages the room of the bar starts at the bottom of the text: a bar of
        // the room (the player bar, 48 px) ends 4 px over the bottom of the sheet, and a
        // taller one (the offer of a voice) grows down over the foot to the line of the
        // footer. For an offer taller than that (a note of more lines) the pages keep more
        // room under their text, from its height at its last layout
        // (`Self::with_offer_room`): a new height lays the pages out again in the next
        // frame. Until then the offer keeps its bottom at the floor and grows up: the
        // anchor ends at the floor and is at least as high as the room under the text,
        // which holds the bar at its top.
        let anchor = match self.model.pages.geometry.filter(|g| !g.scroll) {
            Some(g) => {
                let text_bottom = self.bars_room().0 + g.page_height - g.margin_bottom;
                let floor = self.offer_floor();
                let height = f32::from(window.viewport_size().height);
                let offer_height = self.paint.offer_height.clone();
                let offer = self.model.listen.offer.is_some();
                anchor
                    .bottom(px(floor))
                    .min_h(px(height - floor - text_bottom))
                    .justify_start()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_end()
                            .min_h(px(g.margin_bottom - 4.0))
                            .when(offer, |d| {
                                d.on_children_prepainted(move |bounds, window, _| {
                                    let Some(panel) = bounds.first() else {
                                        return;
                                    };
                                    let new = f32::from(panel.size.height);
                                    let before = offer_height.replace(Some(new));
                                    // The window ignores a refresh while it draws, so the
                                    // next frame asks for it.
                                    if before.is_none_or(|b| (b - new).abs() > 0.5) {
                                        window.on_next_frame(|window, _| window.refresh());
                                    }
                                })
                            })
                            .child(panel),
                    )
            }
            None => anchor
                .bottom(px(self.player_bottom()))
                .justify_end()
                .child(panel),
        };
        Some(anchor.into_any_element())
    }

    /// The page shows another place than the voice: the slot of the time left holds
    /// "Back to voice" and "Listen here" in its place. The slot keeps its width, so the
    /// bar does not move, and nothing covers the page (`ReaderListeningAway.dc.html`).
    fn render_away(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let action = |id: &'static str,
                      glyph: Icon,
                      label: &'static str,
                      tip: &'static str,
                      accent: bool| {
            let ink = if accent {
                t.colors.accent_ink
            } else {
                t.colors.ink
            };
            div()
                .id(id)
                .debug_selector(move || id.into())
                .flex()
                .flex_none()
                .items_center()
                .gap(px(5.))
                .h(px(28.))
                .px(px(7.))
                .rounded(px(8.))
                .cursor_pointer()
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight(500.))
                .whitespace_nowrap()
                .text_color(color(ink))
                .hover(|s| s.bg(color(t.colors.hover)))
                .child(icon(glyph, 12., color(ink)))
                .child(label)
                .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(tip.into())).into())
        };
        div()
            .id("listen-away")
            .debug_selector(|| "listen-away".into())
            .flex()
            .items_center()
            .gap(px(2.))
            .child(
                action(
                    "listen-back-to-voice",
                    Icon::Return,
                    text!("reader-listen-back-to-voice"),
                    text!("reader-listen-back-to-voice-tip"),
                    false,
                )
                .on_click(cx.listener(|view, _, _, cx| view.back_to_voice(cx))),
            )
            .child(
                action(
                    "listen-from-page",
                    Icon::Play,
                    text!("reader-listen-here"),
                    text!("reader-listen-here-tip"),
                    true,
                )
                .on_click(cx.listener(|view, _, _, cx| view.listen_from_page(cx))),
            )
    }

    fn render_offer(
        &self,
        panel: Stateful<Div>,
        offer: &ListenOffer,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let language = self.model.listen.language.clone();
        let lead = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(32.))
            .rounded_full()
            .bg(color(t.colors.accent_wash))
            .child(icon(Icon::Headphones, 16., color(t.colors.accent_ink)));
        // The text of the UI (13.5 px), not the larger text of the reader window. The
        // offer is as wide as its text needs, up to the room between the margins: a long
        // note (a translation) then keeps few lines, and the offer fits the room under the
        // text in a window of the usual size (`ReaderListenOffer.dc.html`).
        let room = f32::from(window.viewport_size().width) - 2. * OFFER_SIDE;
        let panel = panel
            .py(px(8.))
            .pl(px(10.))
            .pr(px(8.))
            .gap(px(12.))
            .max_w(px(room.max(0.)))
            .text_size(px(13.5))
            .line_height(px(20.));
        let plain = |id: &'static str, label: &'static str| {
            ui::button(id, ui::Kind::Ghost).label(label).build(t)
        };
        match offer {
            ListenOffer::NoVoices => panel
                .child(lead)
                .child(div().flex_1().min_w_0().pr(px(8.)).child(text!(
                    "reader-listen-no-voices",
                    language = ryn_api::language_name(&language)
                )))
                .child(
                    plain("listen-close", text!("reader-listen-close"))
                        .on_click(cx.listener(|view, _, _, cx| view.stop_listening(cx))),
                ),
            ListenOffer::Download(pack) => {
                let downloading = model::offer_progress(pack);
                let text = match &downloading {
                    Some(line) => {
                        let line = job_notice::download_line(t, line, |percent, text| {
                            // The bar says what goes on: "Downloading a natural English
                            // voice". The label takes its measured widths: else it gives
                            // the offer no width, and stands one character on each line
                            // (`docs/ui/gpui.md`, "Text that sizes its parent").
                            job_notice::progress_line_measured(
                                t,
                                window,
                                120.,
                                percent,
                                model::downloading_title(&language, pack),
                                text,
                            )
                        });
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight(600.))
                                    .child(model::downloading_title(&language, pack)),
                            )
                            .child(line)
                    }
                    None => div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .font_weight(gpui::FontWeight(600.))
                                        .child(model::offer_title(&language, pack)),
                                )
                                .child(
                                    div()
                                        .text_color(color(t.colors.ink_2))
                                        .tnum()
                                        .child(model::offer_size(pack)),
                                ),
                        )
                        .child(ui::sm(t).child(model::offer_note(
                            &language,
                            pack,
                            ryn_api::system::NAME,
                        ))),
                };
                let panel = panel
                    .child(lead)
                    .child(div().flex_1().min_w_0().pr(px(8.)).child(text));
                let id = pack.id.clone();
                let failed = matches!(downloading, Some(DownloadLine::Error(_)));
                if downloading.is_some() && !failed {
                    panel.child(
                        ui::button("listen-offer-stop", ui::Kind::Normal)
                            .label(text!("reader-listen-offer-stop"))
                            .build(t)
                            .min_w(px(84.))
                            .on_click(cx.listener(move |view, _, _, cx| {
                                let id = id.clone();
                                view.call(
                                    cx,
                                    move |backend| backend.stop_voice_pack_download(&id),
                                    |view, (), cx| view.stop_listening(cx),
                                );
                            })),
                    )
                } else {
                    panel
                        .child(
                            plain("listen-offer-voices", text!("reader-listen-offer-voices"))
                                .on_click(cx.listener(|view, _, _, cx| view.open_voice_picker(cx))),
                        )
                        .child(
                            plain("listen-offer-later", text!("reader-listen-offer-later"))
                                .on_click(cx.listener(|view, _, _, cx| view.stop_listening(cx))),
                        )
                        .child(
                            ui::button("listen-offer-download", ui::Kind::Primary)
                                .label(if failed {
                                    text!("reader-listen-offer-try-again")
                                } else {
                                    text!("reader-listen-offer-download")
                                })
                                .build(t)
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    let id = id.clone();
                                    view.call(
                                        cx,
                                        move |backend| backend.download_voice_pack(&id),
                                        |view, (), cx| {
                                            if let Some(ListenOffer::Download(pack)) =
                                                &mut view.model.listen.offer
                                            {
                                                pack.state =
                                                    ryn_api::DictionaryState::Downloading {
                                                        done: pack.kept,
                                                        total: Some(pack.size),
                                                        seconds_left: None,
                                                    };
                                            }
                                            view.poll_listening(cx);
                                        },
                                    );
                                })),
                        )
                }
            }
        }
    }

    /// True if a voice of the menu of the voice chip becomes the voice of the book: a book
    /// of a library, outside private reading.
    fn voice_sets_book(&self) -> bool {
        self.model.doc.source.library().is_some() && !self.model.doc.private
    }

    fn render_bar(
        &self,
        panel: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let listen_state = &self.model.listen.state;
        let ink = color(t.colors.ink);
        // Back and forward are plain icon buttons of the bar (`bar_button`, 32 px, a 15 px
        // icon, a tooltip), not small buttons with a label (`ui::small_button`).
        let bar_icon_button = |id: &'static str, glyph: Icon, tip: &'static str| {
            bar_button(
                t,
                id,
                icon(glyph, 15., ink).into_any_element(),
                None,
                Some(tip),
                false,
            )
        };
        let plays = self.model.listen.plays();
        let play = div()
            .id("listen-play")
            .debug_selector(|| "listen-play".into())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(36.))
            .rounded_full()
            .cursor_pointer()
            .bg(color(t.colors.accent))
            // A screen reader hears what the button does: without a name, it takes the text
            // before it, the title of the chapter.
            .a11y(gpui::A11y::labeled(
                gpui::Role::Button,
                super::bars::spoken_tip(if plays {
                    text!("reader-listen-pause-tip")
                } else {
                    text!("reader-listen-play-tip")
                }),
            ))
            .child(icon(
                if plays { Icon::Pause } else { Icon::Play },
                14.,
                color(t.colors.on_accent),
            ))
            .tooltip(move |_, cx| {
                cx.new(|_| {
                    ui::Tooltip(
                        if plays {
                            text!("reader-listen-pause-tip")
                        } else {
                            text!("reader-listen-play-tip")
                        }
                        .into(),
                    )
                })
                .into()
            })
            .on_click(cx.listener(|view, _, _, cx| view.play_pause(cx)));
        let menu = self.popovers.listen_menu;
        // A screen reader hears a chip as a button with the setting and its value ("Speed,
        // 1.5×"), and whether its menu is open, not a meaningless "not pressed" and only
        // its value.
        let chip = |id: &'static str,
                    label: String,
                    spoken: String,
                    description: Option<&'static str>,
                    which: ListenMenu| {
            let mut a11y =
                gpui::A11y::labeled(gpui::Role::Button, spoken).expanded(menu == Some(which));
            if let Some(description) = description {
                a11y = a11y.description(description);
            }
            ui::round_chip(t, id, &label, None, false)
                .a11y(a11y)
                .debug_selector(move || id.into())
                .child(icon(Icon::ChevronDown, 10., color(t.colors.icon)))
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.popovers.listen_menu = if view.popovers.listen_menu == Some(which) {
                        None
                    } else {
                        Some(which)
                    };
                    if view.popovers.listen_menu == Some(ListenMenu::Voice) {
                        view.refresh_voices(cx);
                    }
                    cx.notify();
                }))
        };
        // A slot of its own width: "1.75×" does not move the chips after it.
        let speed_label = model::speed_label(listen_state.speed);
        let speed = chip(
            "listen-speed",
            speed_label.clone(),
            text!("reader-listen-speed-spoken", speed = speed_label.as_str()),
            None,
            ListenMenu::Speed,
        )
        .w(px(SPEED_CHIP))
        .tnum()
        .justify_center();
        let voice_label = model::chip_label(listen_state);
        let voice_spoken = text!(
            "reader-listen-voice-spoken",
            voice = model::spoken_chip_label(listen_state).as_str()
        );
        // The chip says that its choice becomes the voice of the book: Orca says no
        // description of a menu, so the description of the menu is never heard.
        let voice = chip(
            "listen-voice",
            voice_label,
            voice_spoken,
            self.voice_sets_book()
                .then(|| text!("reader-listen-voice-menu-book")),
            ListenMenu::Voice,
        );
        let speed_menu = (menu == Some(ListenMenu::Speed)).then(|| self.speed_menu(cx));
        let voice_menu = (menu == Some(ListenMenu::Voice)).then(|| self.voice_menu(cx));
        // The error, the end, "Preparing the voice…", or the time left in the chapter.
        let left = model::player_left(listen_state);
        let slot = left_slot(t, window);
        panel
            .py(px(6.))
            .pl(px(8.))
            .pr(px(BAR_END))
            .child(
                bar_icon_button(
                    "listen-back",
                    Icon::Previous,
                    text!("reader-listen-previous"),
                )
                .on_click(
                    cx.listener(|view, _, _, cx| view.listen_control(ListenControl::Back, cx)),
                ),
            )
            .child(play)
            .child(
                bar_icon_button("listen-forward", Icon::Next, text!("reader-listen-next"))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.listen_control(ListenControl::Forward, cx)
                    })),
            )
            .child(ui::vsep(t))
            // The gap of the bar alone parts the two chips (`.plr`).
            .child(menu_anchor(speed, speed_menu))
            .child(menu_anchor(voice, voice_menu))
            .child(ui::vsep(t))
            // The time left has a slot of its own width: a new text ("Under 1 min left in
            // chapter") does not move the buttons. A longer text ends with an ellipsis, and
            // its tooltip has all of it.
            // While the page shows another place than the voice, the slot holds "Back to
            // voice" and "Listen here" instead.
            .child(if self.away_from_voice() {
                div()
                    .flex_none()
                    .w(px(slot))
                    .child(self.render_away(cx))
                    .into_any_element()
            } else {
                let full: SharedString = left.unwrap_or_default().into();
                let tip = full.clone();
                div()
                    .id("listen-left")
                    .debug_selector(|| "listen-left".into())
                    .flex_none()
                    .w(px(slot))
                    .pl(px(4.))
                    .overflow_hidden()
                    .text_size(px(12.5))
                    .text_color(color(t.colors.ink_2))
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .when(!tip.is_empty(), |d| {
                        d.tooltip(move |_, cx| cx.new(|_| ui::Tooltip(tip.clone())).into())
                    })
                    .child(full)
                    .into_any_element()
            })
    }

    fn speed_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = self.theme;
        let now = self.model.listen.state.speed;
        // `.menu` of `ReaderListeningSpeed.dc.html`: 132 px wide, without the minimum width
        // of a menu.
        let mut m = ui::menu(t, "listen-speed-menu")
            .tnum()
            .min_w(px(0.))
            .w(px(132.))
            .child(ui::menu_heading(t, text!("reader-listen-speed")));
        for (index, speed) in SPEEDS.into_iter().enumerate() {
            m = m.child(
                ui::menu_item(
                    t,
                    ("listen-speed-item", index),
                    &model::speed_label(speed),
                    (now - speed).abs() < 0.01,
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.model.listen.state.speed = speed;
                    view.listen_control(ListenControl::Speed(speed), cx)
                })),
            );
        }
        m.into_any_element()
    }

    fn voice_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = self.theme;
        let listen_state = &self.model.listen.state;
        let current = listen_state
            .voice
            .as_ref()
            .filter(|_| !listen_state.narration)
            .map(|v| v.id.clone());
        // A screen reader hears what the menu chooses: without a name, the menu takes the
        // name of its first heading, "Natural menu". The menu says that a voice of the menu
        // becomes the voice of the book (`listen::listen_in_voice`), as in Edit details.
        // Orca 46 says no description of a menu: the voice chip says it too.
        let mut menu_a11y =
            gpui::A11y::labeled(gpui::Role::Menu, text!("reader-listen-voice-menu"));
        if self.voice_sets_book() {
            menu_a11y = menu_a11y.description(text!("reader-listen-voice-menu-book"));
        }
        let mut m = ui::menu(t, "listen-voice-menu").w(px(248.)).a11y(menu_a11y);
        let mut first = true;
        // The book's own narration, first (`ReaderNarrationVoice.dc.html`).
        if listen_state.narrated {
            m = m.child(
                ui::menu_row_aside(
                    t,
                    SharedString::from("listen-voice-narration"),
                    text!("listen-narration"),
                    text!("listen-narration-source"),
                    listen_state.narration,
                )
                .on_click(cx.listener(|view, _, _, cx| view.listen_in_narration(cx))),
            );
            first = false;
        }
        for quality in [VoiceQuality::Natural, VoiceQuality::Standard] {
            let voices: Vec<_> = self
                .model
                .listen
                .voices
                .iter()
                .filter(|v| v.quality == quality)
                .collect();
            if voices.is_empty() {
                continue;
            }
            if !first {
                m = m.child(ui::menu_rule(t));
            }
            first = false;
            m = m.child(ui::menu_heading(t, quality.label()));
            for voice in voices {
                let id = voice.id.clone();
                let chosen = current.as_deref() == Some(voice.id.as_str());
                let automatic = chosen && listen_state.automatic;
                // Each voice says its spoken name, with its accent and its quality, as the
                // voice chip and the start of listening say it ("Emma, British, Natural").
                // The voice that Automatic picked says so, as the voice chip does, and what
                // Return on it does: it is not the chosen voice of the book.
                let mut a11y = gpui::A11y::labeled(
                    gpui::Role::MenuItemRadio,
                    model::spoken_voice_choice(voice, automatic),
                )
                .toggled(chosen);
                if automatic {
                    a11y = a11y.description(text!(
                        "reader-listen-voice-automatic-tip",
                        voice = voice.name.as_str()
                    ));
                }
                let row = ui::menu_row_aside(
                    t,
                    SharedString::from(format!("listen-voice-{}", voice.id)),
                    &voice.name,
                    &voice.accent,
                    chosen,
                )
                .a11y(a11y);
                m = m.child(row.on_click(
                    cx.listener(move |view, _, _, cx| view.listen_in_voice(id.clone(), cx)),
                ));
            }
        }
        // A book with an audiobook: it plays only in its voice (`.mnote` of
        // `ReaderListeningVoiceAudiobook.dc.html`, 12 px, padding 4 px 10 px 6 px).
        let note = self.model.listen.audiobook_note().map(|note| {
            div()
                .debug_selector(|| "listen-voice-audiobook-note".into())
                .px(px(10.))
                .pt(px(4.))
                .pb(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(color(t.colors.ink_2))
                .child(note)
        });
        m.child(ui::menu_rule(t))
            .children(note)
            .child(
                ui::menu_command(t, "listen-voices-settings", text!("reader-listen-voices"))
                    .on_click(cx.listener(|view, _, _, cx| view.open_voice_picker(cx))),
            )
            .into_any_element()
    }

    /// "Voices…" of the voice menu and of the offer: the voice picker of
    /// the language of the book, over the reader (`ReaderVoicePicker.dc.html`).
    pub fn open_voice_picker(&mut self, cx: &mut Context<Self>) {
        self.popovers.listen_menu = None;
        let book_language = self.model.doc.book.language.clone();
        let Some(language) = self.model.listen.picker_language(book_language.as_deref()) else {
            return;
        };
        let backend = self.backend.clone();
        let theme = self.theme;
        // The note names the book: the voice with the check reads it, or it keeps a voice
        // of its own (`ReaderVoicePicker.dc.html`).
        let book = PickerBook {
            title: self.model.doc.book.title.clone(),
            own_voice: self.model.listen.book_voices.own.clone(),
        };
        let sheet =
            cx.new(|cx| VoicePickerSheet::new(backend, theme, &language, cx).over_reader(book));
        let subscription = cx.subscribe(&sheet, |view, sheet, event: &PickerEvent, cx| {
            let ready = sheet.read(cx).has_ready_voice();
            if *event == PickerEvent::Closed {
                view.popovers.voice_picker = None;
                // The offer asked for a voice, and one is ready now: listening starts.
                if view.model.listen.offer.is_some() && ready {
                    view.model.listen.offer = None;
                    view.start_listening(cx);
                }
            }
            if view.model.listen.bar_shows() {
                view.refresh_voices(cx);
            }
            cx.notify();
        });
        self.popovers.voice_picker = Some((sheet, subscription));
        cx.notify();
    }

    pub(super) fn render_voice_picker(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (sheet, _) = self.popovers.voice_picker.as_ref()?;
        let theme = self.theme;
        sheet.update(cx, |sheet, _| sheet.theme = theme);
        Some(sheet.clone().into_any_element())
    }
}

/// A chip of the player bar with its menu above it.
fn menu_anchor(chip: Stateful<Div>, menu: Option<AnyElement>) -> Div {
    let mut wrapper = div().relative().flex_none().child(chip);
    if let Some(menu) = menu {
        wrapper = wrapper.child(
            div().absolute().bottom(px(34.)).left_0().child(
                gpui::deferred(
                    gpui::anchored()
                        .anchor(gpui::Corner::BottomLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(menu),
                )
                .with_priority(2),
            ),
        );
    }
    wrapper
}
