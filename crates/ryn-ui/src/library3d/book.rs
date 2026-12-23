//! The book of the 3D library: take-out, read, return, covers, cards, and settings.

use super::*;

impl Library3dView {
    pub fn refresh_reading(&mut self, cx: &mut Context<Self>) {
        let library = self.screen.library_id.clone();
        let task = background::run(
            &self.backend,
            cx,
            move |backend| ryn_view::library3d::actions::refresh_reading(backend, &library),
            |view, books, cx| {
                if let Ok(books) = books {
                    view.reading_changed(&books, cx);
                }
            },
        );
        self._tasks.push(task);
    }

    /// Takes the new markers: the renderer changes the books in place
    /// (`Renderer::update_books`), with no new renderer and no new bake.
    fn reading_changed(&mut self, books: &[Library3dBook], cx: &mut Context<Self>) {
        let Some(library) = self.library.as_mut() else {
            return;
        };
        let updates = library.book_updates(books);
        if updates.is_empty() {
            return;
        }
        self.gpu.borrow_mut().book_updates.extend(updates);
        cx.notify();
    }

    /// "‹ Library" of the book screen (`ViewState::from_3d`), and a reader that did not
    /// open: the view shows again at once, at the same position. The book that the user
    /// took out is on its shelf, and the panel is closed. The view then loads the books
    /// again and takes their status and progress ([`Self::refresh_reading`]).
    pub fn come_back(&mut self, cx: &mut Context<Self>) {
        self.show_shelf(cx);
        self.refresh_reading(cx);
    }

    fn show_shelf(&mut self, cx: &mut Context<Self>) {
        self.end_read();
        self.end_return();
        self.take = None;
        self.screen.panel_slot = None;
        self.take_focus();
        cx.notify();
    }

    /// "‹ Back" from the reader of a read: the read in reverse to the position of the
    /// click (`Library3d::return_from`). Without a read that opened the reader, the view
    /// shows again at once. The close of the book can still store its place: the window calls
    /// [`Self::refresh_reading`] after it.
    pub fn back_from_reader(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(r)) = (&self.library, &self.reading) else {
            self.show_shelf(cx);
            return;
        };
        if !r.sent {
            self.show_shelf(cx);
            return;
        }
        let plan = library.return_from(&r.plan, crate::a11y::less_motion(cx));
        if run::config().is_some() {
            eprintln!(
                "3D run: back from the reader: book {} back to its shelf in {:.2} s",
                plan.slot,
                plan.duration()
            );
        }
        // The window paints the pages where the user stopped (`set_back_pages`); the
        // colour of the reader stays until they show. A run opens no reader.
        let waited = run::config().is_none().then_some(0.0);
        self.returning = Some(Returning {
            plan,
            time: 0.0,
            relock: r.relock,
            share: self.pages.share(),
            waited,
            handed: false,
        });
        self.reading = None;
        self.take = None;
        self.screen.panel_slot = None;
        self.moving = None;
        self.unwash = None;
        // The clock starts again at the first frame: the time in the reader does not count.
        self.last_tick = None;
        self.pointer.unlock();
        self.keys = Input::default();
        self.take_focus();
        cx.notify();
    }

    pub fn return_share(&self) -> Option<f32> {
        self.returning.as_ref().map(|r| r.share)
    }

    pub fn return_waits(&self) -> bool {
        self.returning.as_ref().is_some_and(|r| r.waited.is_some())
    }

    pub fn return_phase(&self) -> Option<ReturnPhase> {
        let r = self.returning.as_ref()?;
        Some(r.plan.phase(r.time))
    }

    pub(super) fn return_frame(&self) -> Option<ReadFrame> {
        let (library, r) = (self.library.as_ref()?, self.returning.as_ref()?);
        Some(library.return_frame(&r.plan, r.time.min(r.plan.duration())))
    }

    pub fn skip_return(&mut self, cx: &mut Context<Self>) {
        self.end_return();
        cx.notify();
    }

    pub(super) fn end_return(&mut self) {
        let (Some(r), Some(library)) = (self.returning.take(), &self.library) else {
            return;
        };
        self.player = Some(Player::take_over(library.world(), r.plan.from));
        self.moving = None;
        self.take = None;
        self.screen.panel_slot = None;
        if r.relock && self.window_active {
            self.pointer.lock();
        }
        if run::config().is_some() {
            eprintln!(
                "3D run: back at the place of the click; the pointer is locked: {}",
                self.pointer.is_locked()
            );
        }
    }

    pub fn cancel_return(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(r)) = (&self.library, &self.returning) else {
            return;
        };
        let at = library.return_frame(&r.plan, r.time);
        let stop = library.cancel_return(&r.plan, r.time);
        let (slot, relock) = (r.plan.slot, r.relock);
        if r.handed {
            self.pages = pages::Pages::Shown { share: r.share };
        }
        self.player = Some(Player::take_over(library.world(), stop.pose));
        self.moving = stop.stand_up.map(|g| Moving {
            transition: Transition::Glide(g),
            time: 0.0,
            then: None,
        });
        self.take = Some(TakeOut {
            slot,
            time: 0.0,
            back: true,
            relock,
            from: Some(at),
        });
        self.returning = None;
        if relock && self.window_active {
            self.pointer.lock();
        }
        if run::config().is_some() {
            eprintln!("3D run: back: stopped by a movement key");
        }
        cx.notify();
    }

    /// Takes the book at `slot` out of its shelf and frees the pointer for its panel. The
    /// take-out notes whether the pointer was locked before it: a take-out with the pointer
    /// free (at the end of the glide of a search) leaves it free after the put-back.
    pub fn take_out(&mut self, slot: usize, cx: &mut Context<Self>) {
        self.log_panel(slot);
        let relock = self.pointer.is_locked();
        self.pointer.unlock();
        self.keys = Input::default();
        self.take = Some(TakeOut {
            slot,
            time: 0.0,
            back: false,
            relock,
            from: None,
        });
        self.screen.panel_slot = Some(slot);
        self.ask_covers(cx);
        cx.notify();
    }

    pub(super) fn log_panel(&self, slot: usize) {
        if run::config().is_none() {
            return;
        }
        if let Some(library) = &self.library {
            let p = state::panel(library.book(slot), library.section(slot), self.screen.level);
            eprintln!(
                "3D run: book {slot} out: {} | {} | {} | {:?} | {}",
                p.kicker,
                p.title,
                p.authors.unwrap_or_default(),
                p.rows,
                p.primary.label(),
            );
        }
    }

    pub fn book_out(&self) -> bool {
        self.take.is_some()
    }

    fn moved_slot(&self) -> Option<usize> {
        if let Some(r) = &self.reading {
            return Some(r.plan.slot);
        }
        if let Some(r) = &self.returning {
            return Some(r.plan.slot);
        }
        self.take.map(|t| t.slot)
    }

    /// Asks the backend for the cover of the moved book on a background thread, once,
    /// unless the renderer has its image. Until the image comes, the book shows the plain
    /// cover.
    pub(super) fn ask_covers(&mut self, cx: &mut Context<Self>) {
        let (Some(slot), Some(library)) = (self.moved_slot(), &self.library) else {
            return;
        };
        let book = library.book(slot);
        let mut gpu = self.gpu.borrow_mut();
        gpu.note_moved(slot as u32);
        if !self.screen.wants_cover(slot, book.has_cover) || gpu.has_cover(slot as u32) {
            return;
        }
        drop(gpu);
        self.screen.begin_cover(slot);
        let (library, id) = (self.screen.library_id.clone(), book.id);
        background::run(
            &self.backend,
            cx,
            move |backend| {
                ryn_view::library3d::actions::ask_covers(backend, &library, id)
                    .map(|bytes| bytes.map(|bytes| covers::decode(&bytes)))
            },
            move |view, cover, cx| view.cover_came(slot, cover, cx),
        )
        .detach();
    }

    /// The cover of the book at `slot` came: the renderer gets it if the book is still a
    /// moved book. A book without a cover, with a cover that does not decode, or whose
    /// cover the backend could not give keeps the plain cover, the log names that cover once,
    /// and the view does not ask again in this visit. If the image comes after the book went
    /// back to its shelf, the view drops it.
    fn cover_came(
        &mut self,
        slot: usize,
        cover: ryn_api::ApiResult<Option<Option<ryn_render3d::Texture>>>,
        cx: &mut Context<Self>,
    ) {
        // A view where nothing moves draws no frame: the cover asks for one.
        cx.notify();
        self.screen
            .apply_cover(slot, matches!(cover, Ok(Some(Some(_)))));
        let id = self.library.as_ref().map_or(0, |l| l.book(slot).id.0);
        match cover {
            Ok(Some(Some(image))) => {
                if self.moved_slot() == Some(slot) {
                    self.gpu.borrow_mut().give_cover(slot as u32, image);
                }
            }
            Ok(Some(None)) => {
                eprintln!("3D library: the cover of book {id} does not decode");
            }
            Ok(None) => {}
            Err(e) => {
                eprintln!("3D library: the cover of book {id}: {}", e.message);
            }
        }
    }

    pub fn covers_for_renderer(&self) -> Vec<(u32, (u32, u32))> {
        self.gpu
            .borrow()
            .covers
            .iter()
            .map(|(book, image)| (*book, (image.width, image.height)))
            .collect()
    }

    pub fn put_back(&mut self, cx: &mut Context<Self>) {
        self.put_back_and_lock(true, cx);
    }

    /// Puts the book in the hand back ("Put back", Esc, a movement key, or a click on the
    /// scene). If `lock` is true and the pointer was locked before the take-out, the put-back
    /// locks the pointer again: the mouse then turns the view at once, without a click. The
    /// lock needs the key window: if the window is in the background, the pointer stays free.
    /// "/" and a key of the shelf navigation give `lock` false: the pointer stays free.
    pub(super) fn put_back_and_lock(&mut self, lock: bool, cx: &mut Context<Self>) {
        if let Some(take) = &mut self.take
            && !take.back
        {
            let done = (take.time / TAKE_OUT_TIME).min(1.0);
            take.back = true;
            take.time = (1.0 - done) * PUT_BACK_TIME;
            // The lock needs the key window: the pointer stays free in the background.
            if lock && take.relock && self.window_active {
                self.pointer.lock();
            }
            if run::config().is_some() {
                eprintln!(
                    "3D run: put back book {}; the pointer is locked: {}",
                    take.slot,
                    self.pointer.is_locked()
                );
            }
        }
        self.screen.panel_slot = None;
        cx.notify();
    }

    /// The main button of the panel ("Read", "Continue reading", "Read privately", or
    /// "Open"): the panel hides, the user carries the book to the nearest place to read,
    /// lays it down, and opens it; then the reader (or the other app) opens.
    pub fn read(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = self.panel() else { return };
        let (Some(library), Some(slot), Some(from)) =
            (&self.library, self.screen.panel_slot, self.pose())
        else {
            return;
        };
        // A take-out that is not over goes on in the hand first.
        let held = self
            .take
            .filter(|t| !t.back && t.slot == slot)
            .map_or(TAKE_OUT_TIME, |t| t.time);
        let plan = library.read(slot, from, held, crate::a11y::less_motion(cx));
        if run::config().is_some() {
            eprintln!(
                "3D run: read: book {slot} ({}) {} in {:.2} s",
                panel.primary.label(),
                match &plan.place {
                    Some(p) => format!(
                        "to the {:?} at {:.1} {:.1} {:.1}",
                        p.surface, p.spot.x, p.spot.y, p.spot.z
                    ),
                    None => "in the hand: no place to read near".to_owned(),
                },
                plan.duration()
            );
        }
        self.reading = Some(Reading {
            plan,
            time: 0.0,
            action: panel.primary,
            sent: false,
            relock: self.take.is_some_and(|t| t.relock),
        });
        self.prepare_pages(slot, panel.primary, cx);
        self.take = None;
        self.screen.panel_slot = None;
        self.moving = None;
        self.unwash = None;
        self.pointer.unlock();
        self.keys = Input::default();
        cx.notify();
    }

    pub fn read_phase(&self) -> Option<ReadPhase> {
        let r = self.reading.as_ref()?;
        Some(if r.sent {
            ReadPhase::Done
        } else {
            r.plan.phase(r.time)
        })
    }

    pub(super) fn read_frame(&self) -> Option<ReadFrame> {
        let (library, r) = (self.library.as_ref()?, self.reading.as_ref()?);
        Some(library.read_frame(&r.plan, r.time.min(r.plan.duration())))
    }

    pub fn skip_read(&mut self, cx: &mut Context<Self>) {
        if let Some(r) = &mut self.reading
            && !r.sent
        {
            r.time = r.plan.duration();
            self.finish_read(cx);
        }
    }

    pub fn cancel_read(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(r)) = (&self.library, &self.reading) else {
            return;
        };
        if r.sent {
            return;
        }
        let at = library.read_frame(&r.plan, r.time);
        let stop = library.cancel_read(&r.plan, r.time);
        let (slot, relock) = (r.plan.slot, r.relock);
        self.player = Some(Player::take_over(library.world(), stop.pose));
        self.moving = stop.stand_up.map(|g| Moving {
            transition: Transition::Glide(g),
            time: 0.0,
            then: None,
        });
        self.take = Some(TakeOut {
            slot,
            time: 0.0,
            back: true,
            relock,
            from: Some(at),
        });
        self.reading = None;
        if relock && self.window_active {
            self.pointer.lock();
        }
        if run::config().is_some() {
            eprintln!("3D run: read: stopped by a movement key");
        }
        cx.notify();
    }

    pub(super) fn finish_read(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(r)) = (&self.library, &mut self.reading) else {
            return;
        };
        r.sent = true;
        let (slot, action) = (r.plan.slot, r.action);
        let book = library.book(slot).id;
        if run::config().is_some() {
            // The reader does not open: "‹ Back" comes at once.
            eprintln!(
                "3D run: read: the {} of book {slot} would open",
                action.label()
            );
            self.back_from_reader(cx);
            return;
        }
        let opens = state::read_opens(action);
        cx.emit(match opens {
            state::ReadOpens::OtherApp => Library3dEvent::Open(book),
            state::ReadOpens::Reader { private } => Library3dEvent::Read { book, private },
        });
        if opens == state::ReadOpens::OtherApp {
            self.end_read();
            self.unwash = Some(0.0);
        }
        cx.notify();
    }

    pub(super) fn end_read(&mut self) {
        if let (Some(r), Some(library)) = (self.reading.take(), &self.library) {
            self.player = Some(Player::take_over(library.world(), r.plan.from));
            self.moving = None;
            self.take = None;
            self.screen.panel_slot = None;
        }
    }

    /// Closes the card that shows. The card of the controls never shows again by itself.
    pub fn close_card(&mut self, cx: &mut Context<Self>) {
        let Some(closed) = self.screen.close_card() else {
            return;
        };
        // A screen reader hears that the card closed and that the next Escape leaves.
        self.screen.say(state::card_closed().to_owned());
        if closed.save_settings {
            self.save_settings(cx);
        }
        cx.notify();
    }

    pub fn show_controls(&mut self, cx: &mut Context<Self>) {
        self.pointer.unlock();
        self.screen.show_controls();
        cx.notify();
    }

    fn save_settings(&mut self, cx: &mut Context<Self>) {
        let settings = self.screen.settings.clone();
        background::send(&self.backend, cx, move |backend| {
            ryn_view::library3d::actions::save_settings(backend, &settings)
        });
        self.share_settings(cx);
    }

    /// Gives the settings of the visit to the Settings window, if they are the stored ones.
    pub(super) fn share_settings(&mut self, cx: &mut Context<Self>) {
        if let Some(settings) = self.screen.settings_to_share() {
            cx.emit(Library3dEvent::Settings(settings));
        }
    }

    pub fn set_settings(&mut self, settings: Library3dSettings, cx: &mut Context<Self>) {
        self.screen.take_settings(settings);
        cx.notify();
    }
}
