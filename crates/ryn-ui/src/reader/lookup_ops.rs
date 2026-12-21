//! The steps of a dictionary lookup: the word under the pointer, the word menu, the entry
//! of a word, the saved words, the speech, and the choice of a dictionary. The rules and
//! the backend calls are in `ryn_view::reader::lookup`.

use ryn_view::reader::lookup::{self as actions, ChosenReading, PickStart, SpeechStart};

use super::*;

impl ReaderView {
    /// Looks up the word at canonical offset `offset` of the current chapter and opens
    /// the lookup popover, as a hold does.
    pub fn look_up_at(&mut self, offset: u32, cx: &mut Context<Self>) {
        self.pointer.press_serial += 1;
        self.look_up(offset, cx);
    }

    /// A right-click on the character at canonical offset `offset` of the current
    /// chapter, at window position `at`: the menu of the selection under it, else of the
    /// highlight under it, else of its word as a new selection.
    pub fn open_word_menu_at(&mut self, offset: u32, at: (f32, f32), cx: &mut Context<Self>) {
        self.pointer.press_serial += 1;
        let kept = self
            .model
            .kept_selection(offset, self.pointer.press.is_some());
        self.close_popovers(cx);
        let chapter = self.text_chapter();
        let target = self
            .model
            .menu_target(chapter, offset, kept, |r| self.model.bare_word(chapter, r));
        self.model.marks.select_menu_target(&target);
        self.open_menu(offset, at, target, cx);
    }

    /// Opens the right-click menu of `target` at `at` when the backend has the readings
    /// of the word at `offset`, unless a newer press or right-click has started. Without
    /// an entry, the menu has no "Look up" item.
    fn open_menu(
        &mut self,
        offset: u32,
        at: (f32, f32),
        target: MenuTarget,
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
        self.call(
            cx,
            move |backend| actions::open_menu(backend, &asked),
            move |view, found, _| {
                if view.pointer.press_serial != serial || view.pointer.press.is_some() {
                    return;
                }
                let menu =
                    actions::WordMenu::from_reply(found, context, target, view.model.doc.private);
                view.popovers.lookup_measure = Rc::default();
                view.popovers.word_menu = Some(WordMenu::new(menu, at));
            },
        );
    }

    /// Asks the backend for the readings of the word at `offset`, with its paragraph.
    /// When the answer comes, it opens the popover, unless a newer press has started or
    /// the press has become a drag.
    pub(super) fn look_up(&mut self, offset: u32, cx: &mut Context<Self>) {
        let Some(context) = self.model.lookup_context(self.text_chapter(), offset) else {
            return;
        };
        let serial = self.pointer.press_serial;
        let asked = context.clone();
        self.call(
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

    /// Saves the term of the reading that shows to My Words, with this book, or removes it
    /// if it is saved. The label and the state of the button are the only feedback: a
    /// screen reader hears "pressed" or "not pressed" once, not a live status, the state,
    /// and a new name for one change.
    pub fn toggle_saved_word(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.model.saved_word_request() else {
            return;
        };
        let (term, saved) = (request.term.clone(), request.saved);
        self.call(
            cx,
            move |backend| actions::toggle_saved_word(backend, &request),
            move |view, (), _| {
                view.model.marks.apply_saved_word(&term, saved);
            },
        );
    }

    /// Speaks the term of the reading that shows, in the language of the book, or stops
    /// it if it speaks. The state of the speak button is the only feedback; it goes back
    /// to rest when the speech ends.
    pub fn toggle_speech(&mut self, cx: &mut Context<Self>) {
        let request = match self.model.begin_speech() {
            SpeechStart::Closed => return,
            SpeechStart::Stop => {
                self.stop_speech(cx);
                return;
            }
            SpeechStart::Speak(request) => request,
        };
        self.load_voice(cx);
        let turn = request.turn;
        // The speech blocks its thread until it ends or stops.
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

    /// Closes the lookup popover and stops its speech.
    pub(super) fn take_lookup(&mut self, cx: &mut Context<Self>) -> Option<LookupPopover> {
        self.stop_speech(cx);
        self.model.marks.lookup.take()
    }

    pub fn toggle_dictionaries(&mut self, cx: &mut Context<Self>) {
        if self.model.marks.toggle_dictionaries() {
            cx.notify();
        }
    }

    /// Looks the text up again in dictionary `source`, which becomes the default of the
    /// next lookups.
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
            cx,
            move |backend| actions::pick_dictionary(backend, &asked, &source),
            move |view, found, _| {
                if view.model.marks.apply_pick_dictionary(found, context) {
                    view.popovers.lookup_measure = Rc::default();
                }
            },
        );
    }

    /// Look up in the menu of the text: the Look up dialog with reading `index`. The menu
    /// keeps the focus until the dialog shows and takes it ([`WordMenu::storing`]): the
    /// dialog does not show in its first frame, where it is measured, and if the page took
    /// the focus in that frame, Orca would read the line and the place before the dialog.
    /// `render_word_menu` closes the menu in the frame that shows the dialog.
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

    /// Shows reading `index` of the lookup popover: a tab. Another tab stops the speech.
    pub fn choose_reading(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.model.marks.is_other_reading(index) {
            self.stop_speech(cx);
        }
        match self.model.marks.choose_reading(index) {
            ChosenReading::Missing => {}
            ChosenReading::Same => cx.notify(),
            ChosenReading::Other => {
                // Each tab opens at the top of its body; the tabs share one scroll.
                self.popovers.lookup_measure.scroll_to_top();
                cx.notify();
            }
        }
    }
}
