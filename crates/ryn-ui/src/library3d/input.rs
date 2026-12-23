//! The keys, the pointer, and the search of the 3D library: the input of
//! `Library3dView`.

use super::*;

/// Sets a key of the movement. True if `key` is a key of the movement. C and V are not:
/// they change the stance with one press (`Library3dView::on_key_down`). The arrow keys are
/// not: they are the keys of the shelf navigation (`walk`).
fn movement_key(keys: &mut Input, key: &str, down: bool) -> bool {
    match key {
        "w" => keys.forward = down,
        "s" => keys.back = down,
        "a" => keys.left = down,
        "d" => keys.right = down,
        "space" => keys.jump = down,
        _ => return false,
    }
    true
}

impl Library3dView {
    pub fn pointer_locked(&self) -> bool {
        self.pointer.is_locked()
    }

    pub fn search_rows(&self) -> Vec<SearchRow> {
        self.library
            .as_ref()
            .map(|l| state::search_rows(&self.screen.search_results, &l.books))
            .unwrap_or_default()
    }

    /// The keys of the view (the key context `Library3d`; ⌘[ leaves through its binding).
    ///
    /// - W, A, S, D walk, Shift runs, Space jumps, C crouches, V rises on tiptoe
    ///   (`movement::Input`). The movement runs once per frame (`Player::update`), and the
    ///   camera of the frame is the interpolated pose. The arrow keys, Page Up, Page Down,
    ///   L, and Return are the keys of the shelf navigation, not movement keys.
    /// - C and V act when they go down, not while they are held: the view gives the press to
    ///   the player for one frame (`Input::crouch`, `Input::tiptoe`), and the player keeps
    ///   it for its next step, also if the key comes up before the frame. While a book is
    ///   out or a glide goes on, C and V do nothing. C and V are not movement keys.
    /// - A movement key stops a glide (the player takes over at the pose of the glide),
    ///   puts a book back, and ends the shelf navigation (the caption and the outline go).
    ///   Exception: while a book is out, Space and Return press the button of the panel
    ///   that has the focus. The repeats of a held key stop no glide.
    /// - If the search is open, the keys go to the field.
    /// - During a read at a table, Return and Esc open the reader at once, a movement key
    ///   stops the read, and the other keys do nothing. During the return from the reader,
    ///   Return and Esc end the return at once, and a movement key stops it.
    /// - Esc closes a card, puts a book back, frees the pointer, or leaves, in this order.
    /// - "/" opens the search. "?" (Shift-/) shows the card of the controls. A key of the
    ///   shelf walk (an arrow key, Page Up, Page Down, or L) closes a card first, so that a
    ///   keyboard user walks at once.
    pub(super) fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let k = &event.keystroke;
        let m = k.modifiers;
        if m.platform || m.control || m.alt {
            return;
        }
        // The state "failed": Escape leaves, as its button does; Return and Space press the
        // button, which has the focus.
        if self.screen.failed.is_some() {
            if k.key == "escape" {
                self.leave(cx);
                cx.stop_propagation();
            }
            return;
        }
        if self.screen.search_open {
            return;
        }
        self.keys.run = m.shift;
        let key = k.key.as_str();
        if self.returning.is_some() {
            // On the way back from the reader: Return and Esc end it at once; a movement
            // key stops it; the other keys do nothing.
            if matches!(key, "enter" | "escape") {
                self.skip_return(cx);
            } else if movement_key(&mut self.keys, key, true) && !event.is_held {
                self.cancel_return(cx);
            }
            cx.stop_propagation();
            return;
        }
        if self.reading.is_some() {
            // During a read: Return and Esc open the reader at once; a movement key stops
            // the read; the other keys do nothing.
            if matches!(key, "enter" | "escape") {
                self.skip_read(cx);
            } else if movement_key(&mut self.keys, key, true) && !event.is_held {
                self.cancel_read(cx);
            }
            cx.stop_propagation();
            return;
        }
        if key == "/" && m.shift || k.key_char.as_deref() == Some("?") {
            self.show_controls(cx);
            return;
        }
        match key {
            "/" => {
                self.open_search(window, cx);
                return;
            }
            "escape" => {
                self.escape(cx);
                return;
            }
            "enter" if !self.screen.cards.is_empty() => {
                self.close_card(cx);
                return;
            }
            // With a book out, Return and Space press the button of the panel that has
            // the focus.
            "enter" | "space" if self.screen.panel_slot.is_some() => return,
            "enter" => {
                if !event.is_held {
                    self.take_out_in_front(cx);
                }
                cx.stop_propagation();
                return;
            }
            _ => {}
        }
        // A key of the shelf walk closes the card of the controls first: a keyboard user
        // walks at once.
        if !self.screen.cards.is_empty()
            && matches!(
                key,
                "left" | "right" | "up" | "down" | "pageup" | "pagedown" | "l"
            )
        {
            self.close_card(cx);
        }
        if self.screen.cards.is_empty() && self.walk_key(key, cx) {
            cx.stop_propagation();
            return;
        }
        if matches!(key, "c" | "v") {
            // C crouches and V rises on tiptoe: one press, which the player takes at its
            // next step (`Player::update`), also if the key comes up before the frame.
            if !event.is_held && self.moving.is_none() && self.screen.panel_slot.is_none() {
                if key == "c" {
                    self.keys.crouch = true;
                } else {
                    self.keys.tiptoe = true;
                }
                cx.notify();
            }
            cx.stop_propagation();
            return;
        }
        if movement_key(&mut self.keys, key, true) {
            // A movement key ends the shelf navigation, stops a glide, and puts a book
            // back. The repeats of a held key stop nothing: the stand-up after a stopped
            // read goes on.
            self.screen.free_walk();
            self.arrival = None;
            if self.moving.is_some() && !event.is_held {
                self.stop_moving();
            }
            if self.screen.panel_slot.is_some() {
                self.put_back(cx);
            }
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub(super) fn on_key_up(&mut self, event: &KeyUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.keys.run = event.keystroke.modifiers.shift;
        if movement_key(&mut self.keys, event.keystroke.key.as_str(), false) {
            cx.notify();
        }
    }

    pub(super) fn on_modifiers(
        &mut self,
        event: &ModifiersChangedEvent,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        self.keys.run = event.modifiers.shift;
    }

    fn escape(&mut self, cx: &mut Context<Self>) {
        if !self.screen.cards.is_empty() {
            self.close_card(cx);
        } else if self.screen.panel_slot.is_some() {
            self.put_back(cx);
        } else if self.pointer.is_locked() {
            self.pointer.unlock();
            cx.notify();
        } else {
            self.leave(cx);
        }
    }

    pub fn lock_pointer(&mut self, cx: &mut Context<Self>) {
        if self.library.is_some() {
            self.pointer.lock();
            cx.notify();
        }
    }

    /// Types `text` into the search field (the capture of the search).
    pub fn set_search_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |input, cx| input.set_text(text, cx));
        self.search(text, cx);
    }

    /// Frees the pointer and lets go of the held keys: an alert over the view takes the
    /// input, also the release of the keys.
    pub(crate) fn release_input(&mut self, cx: &mut Context<Self>) {
        self.pointer.unlock();
        self.keys = Input::default();
        cx.notify();
    }

    pub fn leave(&mut self, cx: &mut Context<Self>) {
        self.pointer.unlock();
        cx.emit(Library3dEvent::Leave);
    }

    /// A click on the scene has the first of these results that applies:
    ///
    /// - If the search is open, the click closes the search.
    /// - If a card shows, the click does nothing.
    /// - If a read at a table goes on, the click opens the reader at once.
    /// - If the return from the reader goes on, the click ends the return at once.
    /// - If a book is out, the click puts the book back.
    /// - If the pointer is free, the click locks the pointer.
    /// - If the pointer is locked, the click picks along the middle of the view from the
    ///   eye of the stance (`Library3d::pick`). A book comes out; a sign or a line of a
    ///   directory starts a route to its place (`route_to_place`).
    ///
    /// A click on the scene also ends the shelf navigation.
    pub(super) fn on_scene_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if run::config().is_some() {
            eprintln!(
                "3D run: mouse down at {:?}, locked {}, search {}, cards {}, panel {:?}",
                event.position,
                self.pointer.is_locked(),
                self.screen.search_open,
                self.screen.cards.len(),
                self.screen.panel_slot
            );
        }
        if self.screen.search_open {
            self.close_search(window, cx);
            return;
        }
        if !self.screen.cards.is_empty() {
            return;
        }
        if self.reading.is_some() {
            self.skip_read(cx);
            return;
        }
        if self.returning.is_some() {
            self.skip_return(cx);
            return;
        }
        if self.screen.panel_slot.is_some() {
            self.put_back(cx);
            return;
        }
        window.focus(&self.focus);
        // The mouse takes over from the shelf navigation.
        self.screen.free_walk();
        if !self.pointer.is_locked() {
            if self.library.is_some() {
                self.pointer.lock();
                cx.notify();
            }
            return;
        }
        let (Some(library), Some(pose)) = (self.library.as_ref(), self.pose()) else {
            return;
        };
        let pick = library.pick(pose.eye, pose.direction());
        if run::config().is_some() {
            eprintln!("3D run: a click on the scene picks {pick:?}");
        }
        match pick {
            Some(Pick::Book(slot)) => self.take_out(slot, cx),
            Some(Pick::Sign(place)) | Some(Pick::DirectoryLine { place, .. }) => {
                self.glide_to_place(place, crate::a11y::less_motion(cx), cx)
            }
            None => {}
        }
    }

    pub fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.library.is_none() {
            return;
        }
        self.pointer.unlock();
        self.keys = Input::default();
        if self.screen.panel_slot.is_some() {
            self.put_back_and_lock(false, cx);
        }
        self.screen.open_search();
        self.search_input
            .update(cx, |input, cx| input.set_text("", cx));
        window.focus(&self.search_input.focus_handle(cx));
        cx.notify();
    }

    pub(super) fn close_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.screen.search_open = false;
        window.focus(&self.focus);
        cx.notify();
    }

    pub fn search(&mut self, text: &str, cx: &mut Context<Self>) {
        if let Some(library) = &self.library {
            self.screen
                .apply_search(library.search.search(&library.books, text));
            cx.notify();
        }
    }

    pub(super) fn move_search(&mut self, step: isize, cx: &mut Context<Self>) {
        if self.screen.move_search(step) {
            cx.notify();
        }
    }

    pub fn go_to_match(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        let Some(slot) = self.screen.go_to_match(index) else {
            return;
        };
        self.focus_next = true;
        self.glide_to(slot, crate::a11y::less_motion(cx), cx);
    }

    pub fn glide_to(&mut self, slot: usize, reduce_motion: bool, cx: &mut Context<Self>) {
        let (Some(library), Some(start)) = (self.library.as_ref(), self.pose()) else {
            return;
        };
        // At the end a screen reader says where the book stands, and the arrow keys go on
        // from it.
        let words = state::spoken_place(&library.layout.location(slot), library.book(slot), None);
        let route = library.route_to_book(start.eye, slot);
        self.moving = Some(Moving {
            transition: route.transition(start, reduce_motion),
            time: 0.0,
            then: Some(slot),
        });
        self.arrival = Some(words);
        self.screen.cursor = Some(slot);
        self.pointer.unlock();
        self.keys = Input::default();
        cx.notify();
    }

    pub fn glide_to_place(&mut self, place: usize, reduce_motion: bool, cx: &mut Context<Self>) {
        let (Some(library), Some(start)) = (self.library.as_ref(), self.pose()) else {
            return;
        };
        let Some(route) = library.route_to_place(start.eye, place) else {
            return;
        };
        let words = library.layout.places.get(place).map(|p| {
            let genres: Vec<_> = p.runs.iter().map(|r| r.genre).collect();
            state::place_arrival(p.kind, p.number, &genres)
        });
        if run::config().is_some()
            && let Some(p) = library.layout.places.get(place)
        {
            eprintln!(
                "3D run: glide to place {place} (number {}, floor {}, side {}, centre {:.1} {:.1} {:.1}, sign {:?}); it ends at eye {:.1} {:.1} {:.1}",
                p.number,
                p.floor,
                p.side,
                p.centre.x,
                p.centre.y,
                p.centre.z,
                p.sign,
                route.end().eye.x,
                route.end().eye.y,
                route.end().eye.z,
            );
        }
        self.moving = Some(Moving {
            transition: route.transition(start, reduce_motion),
            time: 0.0,
            then: None,
        });
        self.keys = Input::default();
        self.arrival = words;
        self.screen.free_walk();
        cx.notify();
    }
}
