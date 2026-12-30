use ryn_view::reader::lookup::{self as actions, ChosenReading, PickStart, SpeechStart};

use super::*;

pub(super) fn word_not_looked_up(reason: &str) -> String {
    ryn_text::text!("reader-word-not-looked-up", reason = reason)
}

impl ReaderView {
    pub fn look_up_at(&mut self, offset: u32, cx: &mut Context<Self>) {
        self.pointer.press_serial += 1;
        self.look_up(offset, cx);
    }

    pub fn open_word_menu_at(&mut self, offset: u32, at: (f32, f32), cx: &mut Context<Self>) {
        self.pointer.press_serial += 1;
        let kept = self
            .model
            .kept_selection(offset, self.pointer.press.is_some());
        let keeps = kept.is_some();
        self.close_popovers(cx);
        let chapter = self.text_chapter();
        let target = self
            .model
            .menu_target(chapter, offset, kept, |r| self.model.bare_word(chapter, r));
        self.model.marks.select_menu_target(&target);
        self.open_menu(offset, at, target, keeps, cx);
    }

    fn open_menu(
        &mut self,
        offset: u32,
        at: (f32, f32),
        target: MenuTarget,
        keeps: bool,
        cx: &mut Context<Self>,
    ) {
        let serial = self.pointer.press_serial;
        let Some(context) = self.model.lookup_context(self.text_chapter(), offset) else {
            let menu = actions::WordMenu::without_readings(target, self.model.doc.private);
            self.popovers.word_menu = Some(WordMenu::new(menu, at));
            cx.notify();
            return;
        };
        let asked = context.clone();
        self.call_result(
            cx,
            move |backend| actions::open_menu(backend, &asked),
            move |view, found, _| {
                if view.pointer.press_serial != serial || view.pointer.press.is_some() {
                    return true;
                }
                let menu = view.model.word_menu(found, context, target, keeps);
                view.popovers.lookup_measure = Rc::default();
                view.popovers.word_menu = Some(WordMenu::new(menu, at));
                true
            },
        );
    }

    pub(super) fn look_up(&mut self, offset: u32, cx: &mut Context<Self>) {
        let Some(context) = self.model.lookup_context(self.text_chapter(), offset) else {
            return;
        };
        let serial = self.pointer.press_serial;
        let asked = context.clone();
        self.call(
            word_not_looked_up,
            cx,
            move |backend| actions::look_up(backend, &asked),
            move |view, found, cx| {
                let current = view.pointer.press_serial == serial
                    && view
                        .pointer
                        .press
                        .is_none_or(|p| p.serial == serial && !p.moved);
                if !current {
                    return;
                }
                let Some(popover) = LookupPopover::from_reply(found, context) else {
                    return;
                };
                view.close_popovers(cx);
                view.popovers.lookup_measure = Rc::default();
                if view.model.marks.show_lookup(popover) {
                    view.load_dictionaries(cx);
                }
            },
        );
    }

    pub fn toggle_saved_word(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.model.saved_word_request() else {
            return;
        };
        let (term, saved) = (request.term.clone(), request.saved);
        let store = actions::begin_toggle_saved_word(&open_stores(cx), request);
        self.store_past_close(
            cx,
            store,
            move |view, result, cx| {
                match result {
                    Ok(()) => view.model.marks.apply_saved_word(&term, saved),
                    Err(error) => view.show_failure(already_said, error),
                }
                cx.notify();
            },
            |result| Some(Change::WordNotStored(result.err()?.message)),
        );
    }

    pub fn toggle_speech(&mut self, cx: &mut Context<Self>) {
        let request = match self.model.begin_speech() {
            SpeechStart::Closed => return,
            SpeechStart::Stop => {
                self.stop_speech(cx);
                return;
            }
            SpeechStart::Speak(request) => request,
        };
        let turn = request.turn;
        self.load_voice(turn, &request.term, cx);
        self.call_result(
            cx,
            move |backend| actions::speak(backend, &request),
            move |view, result, _| view.model.apply_speech(turn, result),
        );
        cx.notify();
    }

    fn stop_speech(&mut self, cx: &mut Context<Self>) {
        if !self.model.marks.begin_stop_speech() {
            return;
        }
        background::send(&self.backend, cx, actions::stop_speaking);
        cx.notify();
    }

    pub(super) fn take_lookup(&mut self, cx: &mut Context<Self>) -> Option<LookupPopover> {
        self.stop_speech(cx);
        self.model.marks.lookup.take()
    }

    pub fn toggle_dictionaries(&mut self, cx: &mut Context<Self>) {
        if self.model.marks.toggle_dictionaries() {
            cx.notify();
        }
    }

    pub fn pick_dictionary(&mut self, source: String, cx: &mut Context<Self>) {
        let context = match self.model.marks.begin_pick_dictionary(&source) {
            PickStart::Closed => return,
            PickStart::Same => {
                cx.notify();
                return;
            }
            PickStart::LookUp(context) => context,
        };
        let asked = context.clone();
        self.call(
            word_not_looked_up,
            cx,
            move |backend| actions::pick_dictionary(backend, &asked, &source),
            move |view, found, _| {
                if view.model.marks.apply_pick_dictionary(found, context) {
                    view.popovers.lookup_measure = Rc::default();
                }
            },
        );
    }

    pub fn open_reading(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(menu) = self.popovers.word_menu.as_mut().filter(|m| !m.storing) else {
            return;
        };
        let popover = menu.menu.clone().into_popover(index);
        self.model.marks.selection = None;
        match popover {
            Some(popover) => {
                menu.storing = true;
                self.take_lookup(cx);
                if self.model.marks.show_lookup(popover) {
                    self.load_dictionaries(cx);
                }
            }
            None => self.popovers.word_menu = None,
        }
        cx.notify();
    }

    pub fn choose_reading(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.model.marks.is_other_reading(index) {
            self.stop_speech(cx);
        }
        match self.model.marks.choose_reading(index) {
            ChosenReading::Missing => {}
            ChosenReading::Same => cx.notify(),
            ChosenReading::Other => {
                self.popovers.lookup_measure.scroll_to_top();
                cx.notify();
            }
        }
    }
}
