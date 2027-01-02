use ryn_api::{ListenControl, ListenState, ListenStatus, ListenTurn, VoiceQuality};
use ryn_text::text;

use ryn_view::download_line::DownloadLine;
use ryn_view::listen::actions::{self as listen, ListenAfter};
use ryn_view::listen::model::{self, SPEEDS};
use ryn_view::listen::picker::PickerBook;
use ryn_view::listen::reader::{self as reader_listen, ListenOffer};
use ryn_view::reader::continuous::{Reach, ReadBy};
use ryn_view::reader::place::setting_not_saved_text;

use crate::job_notice;
use crate::listen::picker::{PickerEvent, VoicePickerSheet};

use super::bars::bar_button;
use super::*;

const BAR_OVER_ROOM: f32 = ryn_view::reader::geometry::SHEET_GAP + 4.0;

const OFFER_SIDE: f32 = 72.;

const POLL: Duration = Duration::from_millis(100);

const SPEED_CHIP: f32 = 72.;
const LEFT_SLOT: f32 = 200.;
const BAR_END: f32 = 14.;
/// The padding, the icon, the gap after the icon, and the padding of an action of the slot.
const AWAY_ACTION: f32 = 7. + 12. + 5. + 7.;
const AWAY_GAP: f32 = 2.;

/// The width is the same in both states, so that the bar does not move when the page leaves the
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

fn voices_not_loaded(reason: &str) -> String {
    text!("listen-voices-not-loaded", reason = reason)
}

fn voice_not_changed(reason: &str) -> String {
    text!("reader-listen-voice-not-changed", reason = reason)
}

fn control_failed(control: &ListenControl) -> fn(&str) -> String {
    match control {
        ListenControl::Pause | ListenControl::Stop => {
            |reason| text!("reader-listen-not-stopped", reason = reason)
        }
        ListenControl::Resume => |reason| text!("reader-listen-not-started", reason = reason),
        ListenControl::Forward | ListenControl::Back | ListenControl::Seek(_) => {
            |reason| text!("reader-listen-not-moved", reason = reason)
        }
        ListenControl::Voice(_) | ListenControl::Narration => voice_not_changed,
        ListenControl::Speed(_) => setting_not_saved_text,
    }
}

impl ReaderView {
    pub(super) fn player_bottom(&self) -> f32 {
        self.bars_room().1 + BAR_OVER_ROOM
    }

    fn offer_floor(&self) -> f32 {
        (self.bars_room().1 - super::bar::FOOTER_LINE_TOP).max(0.0)
    }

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

    pub fn toggle_listen(&mut self, cx: &mut Context<Self>) {
        if self.model.listen.open {
            self.stop_listening(cx);
        } else {
            self.start_listening(cx);
        }
    }

    fn refresh_voices(&mut self, cx: &mut Context<Self>) {
        let language = reader_listen::listening_language(&self.model.doc.book);
        self.call(
            voices_not_loaded,
            cx,
            move |backend| backend.ready_voices(&language),
            |view, voices, cx| {
                view.model.listen.voices = voices;
                cx.notify();
            },
        );
        self.refresh_read_only(cx);
        self.refresh_book_voices(cx);
    }

    fn refresh_read_only(&mut self, cx: &mut Context<Self>) {
        self.call_result(cx, listen::read_only, |view, read_only, _| {
            view.model.listen.read_only = read_only;
            true
        });
    }

    /// An error gives no voices: the reader shows no error for a note.
    fn refresh_book_voices(&mut self, cx: &mut Context<Self>) {
        let book = self
            .model
            .doc
            .source
            .library()
            .cloned()
            .map(|library| (library, self.model.doc.book.book));
        self.call_result(
            cx,
            move |backend| {
                listen::book_voices(backend, book.as_ref().map(|(l, b)| (l, *b)))
                    .unwrap_or_default()
            },
            |view, voices, _| {
                view.model.listen.book_voices = voices;
                true
            },
        );
    }

    pub fn stop_listening(&mut self, cx: &mut Context<Self>) {
        let stop = self.model.listen.close();
        self.popovers.listen_menu = None;
        self.tasks.listen_poll = None;
        if let Some(turn) = stop {
            self.call(
                |reason| text!("reader-listen-not-stopped", reason = reason),
                cx,
                move |backend| listen::control(backend, turn, &ListenControl::Stop),
                |_, _, _| {},
            );
        }
        cx.notify();
    }

    fn start_listening(&mut self, cx: &mut Context<Self>) {
        self.finish_turn(cx);
        if self.model.awaits_last_page() {
            self.tasks.listen_poll = None;
            let turn = self.model.listen.await_page();
            self.call_result(
                cx,
                move |backend| listen::control(backend, turn, &ListenControl::Stop),
                |view, _, cx| {
                    if view.model.listen.awaits_page() {
                        view.poll_listening(cx);
                    }
                    true
                },
            );
            cx.notify();
            return;
        }
        let (chapter, offset) = self.model.listen_start();
        self.start_listening_at(chapter, offset, false, cx);
    }

    fn start_after_download(&mut self, cx: &mut Context<Self>) {
        self.model.listen.offer = None;
        match self.model.listen.start_word {
            Some((chapter, offset)) => self.start_listening_at(chapter, offset, true, cx),
            None => self.start_listening(cx),
        }
    }

    /// With `word`, at the word of `offset`, else at the start of its sentence.
    fn start_listening_at(
        &mut self,
        chapter: u32,
        offset: u32,
        word: bool,
        cx: &mut Context<Self>,
    ) {
        self.model.listen.begin_open();
        self.model.listen.open = true;
        self.model.listen.start_word = word.then_some((chapter, offset));
        self.model.listen.restart_follow();
        self.model.begin_voice((chapter, offset));
        self.refresh_read_only(cx);
        let mut request = reader_listen::request(
            &self.model.doc.book,
            &self.model.doc.source,
            chapter,
            offset,
            word,
        );
        let language = reader_listen::listening_language(&self.model.doc.book);
        self.tasks.listen_poll = None;
        let turn = self.model.listen.begin_start();
        request.listening = turn.listening;
        request.voice = self.model.listen.voice.clone();
        request.paused = self.model.listen.is_paused();
        self.call_result(
            cx,
            move |backend| {
                let start = backend.listen(&request)?;
                let voices = backend.ready_voices(&language).unwrap_or_default();
                Ok((start, voices))
            },
            move |view, reply, cx| {
                let is_current = view.model.listen.end_start(turn);
                let (start, voices) = match reply {
                    Ok(started) => started,
                    Err(error) => {
                        if is_current {
                            view.model.listen.start_failed();
                        }
                        view.show_failure(
                            |reason| text!("reader-listen-not-started", reason = reason),
                            error,
                        );
                        return true;
                    }
                };
                if !is_current {
                    return true;
                }
                view.model.listen.voices = voices;
                view.model.listen.apply_start(start);
                view.close_menu_with_player();
                if view.model.listen.bar_shows() {
                    if !word && view.model.listen.user_moved() {
                        view.start_listening(cx);
                        return true;
                    }
                    let words = reader_listen::spoken_start(&view.model.listen.state);
                    view.model.say(words);
                }
                view.poll_listening(cx);
                view.refresh_book_voices(cx);
                true
            },
        );
        cx.notify();
    }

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

    fn refresh_offer(&mut self, cx: &mut Context<Self>) {
        let Some(ListenOffer::Download(pack)) = &self.model.listen.offer else {
            return;
        };
        let (id, language) = (pack.id.clone(), self.model.listen.language.clone());
        self.call(
            voices_not_loaded,
            cx,
            move |backend| {
                let settings = backend.speak_settings(std::slice::from_ref(&language))?;
                Ok(model::offer_pack(settings, &language, &id))
            },
            |view, pack, cx| {
                let polled = view.model.listen.polls();
                if view.model.listen.apply_offer_pack(pack) {
                    view.start_after_download(cx);
                } else if !polled {
                    view.poll_listening(cx);
                }
            },
        );
    }

    fn listen_tick(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.model.listen.polls() {
            return false;
        }
        if self.model.listen.offer.is_some() {
            self.refresh_offer(cx);
            return true;
        }
        self.keep_place_without_frame(cx);
        if self.model.listen.awaits_page() {
            let starts = self.model.shows_spread() && !self.model.listen.is_paused();
            if starts {
                self.start_listening(cx);
            }
            // A start that succeeds polls again after its reply.
            return !starts;
        }
        // The answer of the page to a word can change the way back to the voice.
        let answers = !self.model.listen.is_answered();
        self.follow_voice(cx);
        let mark = self.model.listen.poll_mark();
        self.call_quietly(
            |reason| text!("reader-listen-not-followed", reason = reason),
            cx,
            listen::listen_state,
            move |view, state, cx| {
                if !view.model.listen.poll_is_current(mark) {
                    return false;
                }
                let ended = matches!(view.model.listen.state.status, ListenStatus::Ended);
                let draws = answers
                    || state != view.model.listen.state
                    || matches!(state.status, ListenStatus::Off);
                if let Some(new) = view.apply_listen_state(state) {
                    if let Some(words) = reader_listen::spoken_chapter(&view.model.doc.book, &new) {
                        view.model.say(words);
                    }
                    view.model.voice_read_on(&new);
                    view.follow_voice(cx);
                }
                if !ended && matches!(view.model.listen.state.status, ListenStatus::Ended) {
                    view.model.say(text!("reader-listen-ended"));
                }
                draws
            },
        );
        true
    }

    fn shows_sentence(&self, chapter: u32, range: &std::ops::Range<u32>) -> bool {
        self.shown_ranges()
            .iter()
            .any(|(c, shown)| *c == chapter && shown.start < range.end && range.start < shown.end)
    }

    fn away_from_voice(&self) -> bool {
        let listen = &self.model.listen;
        if !listen.bar_shows() || !listen.user_moved() || self.is_turning() {
            return false;
        }
        self.model
            .listen
            .spoken_place()
            .is_some_and(|(chapter, range)| {
                !self.shows_sentence(chapter, &range)
                    && !self.waits_for_voice(chapter, &range)
                    && !self.waits_for_page()
            })
    }

    /// Only the load can say if the page of the user holds the words that the voice read.
    fn waits_for_page(&self) -> bool {
        let pages = &self.model.pages;
        let start = self.model.start_before_layout();
        !self.model.shows_spread()
            && !pages.failed.contains(&self.model.place.spread.chapter)
            && self
                .model
                .listen
                .heard()
                .is_some_and(|heard| start.is_some_and(|start| heard.read_past(start)))
    }

    fn waits_for_voice(&self, chapter: u32, range: &std::ops::Range<u32>) -> bool {
        let Some((sentence_chapter, sentence)) = self.model.listen.spoken() else {
            return false;
        };
        if sentence_chapter != chapter {
            return false;
        }
        let ranges = self.shown_ranges().into_iter();
        let of_chapter = ranges
            .filter(|(c, _)| *c == chapter)
            .map(|(_, range)| range);
        let Some(shown) = of_chapter.reduce(|a, b| a.start.min(b.start)..a.end.max(b.end)) else {
            return false;
        };
        reader_listen::waits_for_voice(range, &sentence, &shown)
    }

    fn stays_away(&mut self, heard: &reader_listen::NewPlace) -> bool {
        if !self.model.listen.user_moved() {
            return false;
        }
        if !self.model.shows_spread() {
            let start = self.model.start_before_layout();
            let reads = start.is_some_and(|start| heard.read_past(start));
            if self.model.place.target().is_some() && !reads {
                self.model.listen.answer();
            }
            return true;
        }
        let read = heard.read_some_of(&self.model.text_in_view());
        if read {
            self.model.listen.page_follows();
        } else {
            self.model.listen.answer();
        }
        !read
    }

    /// The user moved ahead on the page of the voice, and a new layout shows that place on a later
    /// page.
    fn is_ahead_of(&self, heard: &reader_listen::NewPlace) -> bool {
        let page = if self.model.shows_spread() {
            self.shown_ranges()
        } else {
            let start = self.model.start_before_layout();
            start.map(|(of, at)| (of, at..at)).into_iter().collect()
        };
        heard.comes_to(&page) && !self.waits_for_voice(heard.place.0, &heard.place.1)
    }

    /// Each poll calls it: the page can answer a word only after its turn or its load ends.
    fn follow_voice(&mut self, cx: &mut Context<Self>) {
        if self.is_turning() {
            return;
        }
        let Some(heard) = self.model.listen.heard() else {
            return;
        };
        if self.stays_away(&heard) || self.model.listen.is_answered() {
            return;
        }
        let goes_back = self.model.listen.went_back();
        let end = self.model.end_ahead().filter(|_| !goes_back);
        if end.is_none() && self.is_ahead_of(&heard) {
            self.model.listen.page_moved();
            return;
        }
        let (chapter, range) = heard.place;
        let read_to = self.model.listen.read_to();
        let last_line = |(chapter, range): &(u32, std::ops::Range<u32>)| {
            let last = range.end.saturating_sub(1).max(range.start);
            let reads = self.model.reads_last_line(*chapter, last, ReadBy::Voice);
            reads.then_some(last)
        };
        let to_end = last_line(&(chapter, range.clone()))
            .filter(|_| read_to.is_some())
            .filter(|_| heard.previous.as_ref().and_then(last_line).is_none())
            .and_then(|last| self.model.scroll_to_end(chapter, last, ReadBy::Voice));
        self.go_with_voice(chapter, &range, to_end, cx);
        self.model.keep_end(end);
        self.model.hear(chapter, range.start, read_to);
        self.model.listen.page_follows();
        self.model.listen.answer();
    }

    /// Without `waits_for_voice`, the page turns back one spread and forward again as listening
    /// starts. Without `stays_at`, each word that no page holds closes the panels.
    fn go_with_voice(
        &mut self,
        chapter: u32,
        range: &std::ops::Range<u32>,
        to_end: Option<f32>,
        cx: &mut Context<Self>,
    ) {
        let shown = self.shows_sentence(chapter, range) && to_end.is_none();
        if shown || self.waits_for_voice(chapter, range) {
            return;
        }
        self.model.end_heard_place();
        let offset = self.model.voice_offset(chapter, range.clone());
        if !self.model.shows_spread() && self.model.place.spread.chapter == chapter {
            // `go_to` closes the open panels and asks for a failed chapter again without a pause.
            self.model.move_before_layout(offset);
            return;
        }
        let shown = self.shown_ranges();
        let reach = || self.model.reach(chapter, offset, &shown, ReadBy::Voice);
        if let Reach::Scroll(dy) = to_end.map_or_else(reach, Reach::Scroll) {
            self.model.read_over_kept_place(chapter, range.start);
            self.scroll_by(dy, cx);
            return;
        }
        let measure = self.paint.measure.clone().map(|(_, _, _, measure)| measure);
        let next = measure.is_some_and(|measure| {
            self.model
                .next_spread_holds(chapter, offset, measure.as_ref())
        });
        if next {
            self.next_page(cx);
        } else if !self.model.stays_at(chapter, offset) {
            self.model.read_over_kept_place(chapter, range.start);
            self.go_to(chapter, offset, cx);
        }
    }

    fn back_to_voice(&mut self, cx: &mut Context<Self>) {
        if let Some((chapter, range)) = self.model.listen.spoken_place() {
            self.model.end_heard_place();
            let offset = self.model.voice_offset(chapter, range);
            self.go_to(chapter, offset, cx);
            self.model.listen.restart_follow();
            cx.notify();
        }
    }

    fn listen_from_page(&mut self, cx: &mut Context<Self>) {
        self.finish_turn(cx);
        let (chapter, offset) = self.model.listen_start();
        self.listen_from(chapter, offset, cx);
    }

    pub fn listen_from_selection(&mut self, cx: &mut Context<Self>) {
        let Some(range) = self.model.marks.selection.clone() else {
            return;
        };
        let chapter = self.text_chapter();
        self.close_popovers(cx);
        self.listen_from(chapter, range.start, cx);
    }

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

    fn listen_from(&mut self, chapter: u32, offset: u32, cx: &mut Context<Self>) {
        let paused = !self.model.listen.plays();
        let can_seek = self.model.listen.can_seek();
        self.model.listen.show_control(&ListenControl::Resume);
        if !can_seek {
            self.start_listening_at(chapter, offset, true, cx);
            return;
        }
        let Some(path) = self.model.doc.book.chapters.get(chapter as usize).cloned() else {
            return;
        };
        let turn = self.model.listen.begin_call();
        self.model.begin_voice((chapter, offset));
        let place = ryn_api::ReadingPosition::new(path, offset);
        self.popovers.listen_menu = None;
        self.call_result(
            cx,
            move |backend| listen::listen_from(backend, turn, place, paused),
            move |view, reply, cx| {
                if reply.is_ok() {
                    view.model.listen.end_seek(turn);
                }
                view.end_listen_call(
                    turn,
                    |reason| text!("reader-listen-not-moved", reason = reason),
                    reply,
                    cx,
                );
                true
            },
        );
        cx.notify();
    }

    fn listen_control(&mut self, control: ListenControl, cx: &mut Context<Self>) {
        self.popovers.listen_menu = None;
        cx.notify();
        if !self.model.listen.show_control(&control) {
            return;
        }
        let turn = self.model.listen.begin_call();
        let failed = control_failed(&control);
        if !matches!(control, ListenControl::Speed(_)) {
            let work = move |backend: &dyn Backend| listen::control(backend, turn, &control);
            self.call_result(cx, work, move |view, reply, cx| {
                view.end_listen_call(turn, failed, reply, cx);
                true
            });
            return;
        }
        let store = listen::begin_speed(&open_stores(cx), turn, control);
        let store = ViewStore::with_work(&store.clone(), Err, move |backend| {
            listen::listen_after_store(backend, &store)
        });
        self.store_past_close(
            cx,
            store,
            move |view, reply, cx| {
                view.end_listen_call(turn, failed, reply, cx);
                cx.notify();
            },
            move |reply| {
                Some(Change::SettingNotStored(
                    not_done(failed)(reply.err()?).message,
                ))
            },
        );
    }

    fn apply_listen_state(&mut self, state: ListenState) -> Option<reader_listen::NewPlace> {
        let new = self.model.listen.apply_state(state);
        self.close_menu_with_player();
        new
    }

    fn close_menu_with_player(&mut self) {
        if !self.model.listen.open {
            self.popovers.listen_menu = None;
        }
    }

    fn end_listen_call(
        &mut self,
        turn: ListenTurn,
        failed: fn(&str) -> String,
        reply: ApiResult<ListenState>,
        cx: &mut Context<Self>,
    ) {
        let is_last = self.model.listen.end_call(turn);
        match reply {
            Ok(state) if is_last => {
                if self.apply_listen_state(state).is_some() {
                    self.follow_voice(cx);
                }
            }
            Ok(_) => {}
            Err(error) => self.show_failure(failed, error),
        }
    }

    pub fn play_pause(&mut self, cx: &mut Context<Self>) {
        let control = match self.model.listen.play_pause() {
            reader_listen::PlayPause::Start => return self.start_listening(cx),
            reader_listen::PlayPause::Nothing => return,
            reader_listen::PlayPause::Pause => ListenControl::Pause,
            reader_listen::PlayPause::Resume => ListenControl::Resume,
        };
        self.listen_control(control, cx);
    }

    /// The state takes the voice before the menu closes: the chip that gets the focus back says the
    /// new voice.
    fn listen_in_voice(&mut self, voice: String, cx: &mut Context<Self>) {
        let sets_book = self.voice_sets_book();
        self.model.listen.choose_voice(&voice, sets_book);
        self.popovers.listen_menu = None;
        self.listen_after_choice(Some(voice.clone()), ListenControl::Voice(voice), cx);
        cx.notify();
    }

    /// The end of the app waits only for the voice of the book, not for the player.
    fn listen_after_choice(
        &mut self,
        voice: Option<String>,
        then: ListenControl,
        cx: &mut Context<Self>,
    ) {
        let library = self.model.doc.source.library().cloned();
        let library = library.filter(|_| self.voice_sets_book());
        let stores = open_stores(cx);
        let book = self.model.doc.book.book;
        let turn = self
            .model
            .listen
            .show_control(&then)
            .then(|| self.model.listen.begin_call());
        let then = turn.map(|turn| (turn, then));
        let store = library.map(|of| listen::begin_voice_of_book(&stores, of, book, voice));
        let Some(store) = store else {
            self.call_result(
                cx,
                move |backend| listen::listen_after(backend, None, then),
                move |view, after, cx| {
                    view.voice_choice_ended(turn, after.reply, cx);
                    true
                },
            );
            return;
        };
        self.model.listen.begin_store();
        let store = ViewStore::with_work(&store.clone(), ListenAfter::refused, move |backend| {
            listen::listen_after(backend, Some(store), then)
        });
        self.store_past_close(
            cx,
            store,
            move |view, after, cx| {
                view.model.listen.end_store();
                view.voice_choice_ended(turn, after.reply, cx);
                cx.notify();
            },
            |after| Some(Change::SettingNotStored(after.stored.err()?.message)),
        );
    }

    fn voice_choice_ended(
        &mut self,
        turn: Option<ListenTurn>,
        reply: ApiResult<Option<ListenState>>,
        cx: &mut Context<Self>,
    ) {
        self.apply_voice_choice(turn, reply, cx);
        self.refresh_book_voices(cx);
    }

    /// `turn`: `None` if no voice needed the choice yet.
    fn apply_voice_choice(
        &mut self,
        turn: Option<ListenTurn>,
        reply: ApiResult<Option<ListenState>>,
        cx: &mut Context<Self>,
    ) {
        match (turn, reply) {
            (Some(turn), reply) => {
                if reply.is_err() {
                    self.model.listen.choice_failed(turn);
                }
                let reply = reply.map(Option::unwrap_or_default);
                self.end_listen_call(turn, voice_not_changed, reply, cx);
            }
            (None, Err(error)) => self.show_failure(voice_not_changed, error),
            (None, Ok(_)) => {}
        }
    }

    fn listen_in_narration(&mut self, cx: &mut Context<Self>) {
        self.model.listen.choose_narration();
        self.popovers.listen_menu = None;
        self.listen_after_choice(None, ListenControl::Narration, cx);
        cx.notify();
    }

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
        .a11y(
            gpui::A11y::labeled(gpui::Role::Button, text!("reader-listen"))
                .toggled(open)
                .description(text!("reader-listen-spoken-tip")),
        )
        .on_click(cx.listener(|view, _, _, cx| view.toggle_listen(cx)))
    }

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
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, _, cx| {
                    cx.stop_propagation();
                    view.leave_other_cards(cx);
                }),
            );
        let panel = match &self.model.listen.offer {
            Some(offer) => self.render_offer(panel, offer, window, cx),
            None => {
                // Orca says the name of a tool bar, but not its description.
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
            .key_context(BAR_CONTEXT)
            .absolute()
            .left_0()
            .right_0()
            .flex()
            .flex_col()
            .items_center();
        // Until the pages are laid out again for a taller offer, it keeps its bottom at the floor
        // and grows up.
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
                                    // The window ignores a refresh while it draws.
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
                            // Without measured widths, the label gives the offer no width and
                            // stands one character on each line.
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
                                    |reason| text!("shared-download-not-stopped", reason = reason),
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
                                    view.store(
                                        |reason| {
                                            text!("shared-download-not-started", reason = reason)
                                        },
                                        cx,
                                        Touched::default(),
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

    fn voice_sets_book(&self) -> bool {
        self.model.doc.source.library().is_some()
            && !self.model.doc.private
            && !self.model.listen.read_only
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
            // Without a name, a screen reader takes the text before the button, the title of the
            // chapter.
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
        // Orca says no description of a menu, so the chip says it.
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
            .child(menu_anchor(speed, speed_menu))
            .child(menu_anchor(voice, voice_menu))
            .child(ui::vsep(t))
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
        // Without a name, a screen reader takes the first heading: "Natural menu".
        let mut menu_a11y =
            gpui::A11y::labeled(gpui::Role::Menu, text!("reader-listen-voice-menu"));
        if self.voice_sets_book() {
            menu_a11y = menu_a11y.description(text!("reader-listen-voice-menu-book"));
        }
        let mut m = ui::menu(t, "listen-voice-menu").w(px(248.)).a11y(menu_a11y);
        let mut first = true;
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
                let mut a11y = gpui::A11y::labeled(
                    gpui::Role::MenuItemRadio,
                    model::spoken_voice_choice(voice, automatic),
                )
                .toggled(chosen);
                if automatic && self.voice_sets_book() {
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

    pub fn open_voice_picker(&mut self, cx: &mut Context<Self>) {
        self.popovers.listen_menu = None;
        let book_language = reader_listen::listening_language(&self.model.doc.book);
        let language = self.model.listen.picker_language(&book_language);
        let backend = self.backend.clone();
        let theme = self.theme;
        let book = self.picker_book();
        let sheet =
            cx.new(|cx| VoicePickerSheet::new(backend, theme, &language, cx).over_reader(book));
        let subscription = cx.subscribe(&sheet, |view, sheet, event: &PickerEvent, cx| {
            let ready = sheet.read(cx).has_ready_voice();
            if *event == PickerEvent::Closed {
                view.popovers.voice_picker = None;
                if view.model.listen.offer.is_some() && ready {
                    view.start_after_download(cx);
                } else {
                    view.refresh_offer(cx);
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

    fn picker_book(&self) -> PickerBook {
        self.model.listen.picker_book(&self.model.doc.book.title)
    }

    pub(super) fn render_voice_picker(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (sheet, _) = self.popovers.voice_picker.as_ref()?;
        let theme = self.theme;
        let book = self.picker_book();
        sheet.update(cx, |sheet, _| {
            sheet.theme = theme;
            sheet.set_book(book);
        });
        Some(sheet.clone().into_any_element())
    }
}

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

#[cfg(test)]
#[path = "listen_without_frames_tests.rs"]
mod without_frames_tests;

#[cfg(test)]
#[path = "listen_slow_chapter_tests.rs"]
mod slow_chapter_tests;

#[cfg(test)]
#[path = "listen_failed_step_tests.rs"]
mod failed_step_tests;

#[cfg(test)]
#[path = "listen_failed_chapter_tests.rs"]
mod failed_chapter_tests;

#[cfg(test)]
#[path = "listen_new_layout_tests.rs"]
mod new_layout_tests;

#[cfg(test)]
#[path = "listen_page_follows_tests.rs"]
mod page_follows_tests;

#[cfg(test)]
#[path = "listen_user_moves_tests.rs"]
mod user_moves_tests;

#[cfg(test)]
#[path = "listen_narration_tests.rs"]
mod narration_tests;

#[cfg(test)]
#[path = "listen_finished_book_tests.rs"]
mod finished_book_tests;

#[cfg(test)]
#[path = "listen_short_last_chapter_tests.rs"]
mod short_last_chapter_tests;

#[cfg(test)]
#[path = "listen_from_last_page_tests.rs"]
mod from_last_page_tests;

#[cfg(test)]
#[path = "listen_last_screen_tests.rs"]
mod last_screen_tests;

#[cfg(test)]
#[path = "listen_start_controls_tests.rs"]
mod start_controls_tests;

#[cfg(test)]
#[path = "listen_before_a_page_tests.rs"]
mod before_a_page_tests;

#[cfg(test)]
#[path = "listen_wait_controls_tests.rs"]
mod wait_controls_tests;

#[cfg(test)]
#[path = "listen_picture_page_tests.rs"]
mod picture_page_tests;

#[cfg(test)]
#[path = "listen_voiceover_tests.rs"]
mod voiceover_tests;
