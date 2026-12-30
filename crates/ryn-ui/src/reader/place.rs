use ryn_view::reader::blocks::Spot;
use ryn_view::reader::place::{BookClose, LinkAction, PositionRequest, close_failure};

use super::*;

/// A window that replaced the reader before the event came does not take the close: it then runs
/// here.
pub(crate) fn pending_close(
    backend: &Arc<dyn Backend>,
    close: BookClose,
    cx: &mut App,
) -> PendingClose {
    let close = close.begin(&crate::shared::open_stores(cx));
    let pending = Arc::new(parking_lot::Mutex::new(Some(close)));
    let (left, backend) = (pending.clone(), backend.clone());
    cx.spawn(async move |cx| {
        let left = left.lock().take();
        if let Some(close) = left {
            let note = close.note.clone();
            let place = cx
                .background_executor()
                .spawn(async move { close.store.store(backend.as_ref()) })
                .await;
            let failure = close_failure(place, note.as_ref()).map(Change::PlaceNotStored);
            let stored = note.filter(|note| note.failure().is_none());
            let stored = stored.map(|note| Change::HighlightStoredAfterClose(note.target));
            for change in failure.into_iter().chain(stored) {
                let _ = cx.update(|cx| crate::shared::publish(change, cx));
            }
        }
    })
    .detach();
    pending
}

impl ReaderView {
    pub fn kept_chapters(&self) -> (usize, usize) {
        self.model.pages.kept_chapters()
    }

    pub fn shows_spread(&self) -> bool {
        self.model.shows_spread()
    }

    pub fn is_loading(&self) -> bool {
        self.model.pages.is_loading()
    }

    pub fn pages_per_spread(&self) -> usize {
        self.model.pages.pages_per_spread()
    }

    pub fn geometry(&self) -> Option<Geometry> {
        self.model.pages.geometry
    }

    pub fn layout(&self, chapter: u32) -> Option<Arc<ChapterLayout>> {
        self.model.pages.layout(chapter)
    }

    pub fn text_origin(&self, _window_width: f32, index: usize) -> Option<(f32, f32)> {
        let geometry = self.model.pages.geometry?;
        if geometry.scroll {
            let shown = self.shown_pages();
            return shown.get(index).map(|page| (page.left, page.top));
        }
        Some((
            geometry.left + index as f32 * geometry.page_width + geometry.margin_x,
            self.bars_room().0 + geometry.margin_top,
        ))
    }

    pub fn current_offset(&self) -> Option<u32> {
        self.model.current_offset()
    }

    pub fn is_turning(&self) -> bool {
        self.model.place.is_turning()
    }

    pub fn turn_target(&self) -> Option<SpreadRef> {
        self.model.place.turn_target()
    }

    pub fn footnote_overflow(&self) -> f32 {
        f32::from(self.popovers.footnote_scroll.max_offset().height)
    }

    pub fn open_first_footnote(&mut self, cx: &mut Context<Self>) -> bool {
        for shown in self.shown_pages() {
            let page = &shown.page;
            let found = page.lines.iter().find_map(|line| {
                line.fragments
                    .iter()
                    .find(|f| f.link.as_ref().is_some_and(|l| l.footnote.is_some()))
                    .map(|f| (line, f))
            });
            let Some((line, fragment)) = found else {
                continue;
            };
            let at = Rect {
                x: shown.left + fragment.x,
                y: shown.top + line.top,
                width: fragment.width,
                height: line.height,
            };
            let link = fragment
                .link
                .clone()
                .expect("the search above took a fragment with a link");
            self.open_footnote(&link, fragment.text.trim().to_owned(), Some(at), cx);
            return true;
        }
        false
    }

    pub fn scroll_footnote_to_end(&self) {
        self.popovers.footnote_scroll.scroll_to_bottom();
    }

    pub fn lookup_scroll_y(&self) -> f32 {
        self.popovers.lookup_measure.scroll_y()
    }

    pub fn scroll_lookup_to_end(&self) {
        self.popovers.lookup_measure.scroll_to_end();
    }

    pub fn turning(&self) -> Option<PageTurn> {
        self.model.place.turning()
    }

    pub fn at_last_spread(&self) -> bool {
        self.model.at_last_spread()
    }

    pub(crate) fn dismiss(&mut self, cx: &mut Context<Self>) -> bool {
        if self.close_menus() {
            cx.notify();
            return true;
        }
        let footnote = self.close_footnote();
        let panel = self.close_text_panel();
        let popovers = self.close_popovers(cx);
        let popovers = self.close_go_to_page() || popovers;
        let selection = self.model.marks.selection.take().is_some();
        if footnote || panel || popovers || selection {
            cx.notify();
        }
        footnote || panel || popovers || selection
    }

    pub(super) fn leave_cards(&mut self, cx: &mut Context<Self>) {
        self.popovers.listen_menu = None;
        self.leave_other_cards(cx);
    }

    /// The player keeps its own menu open.
    pub(super) fn leave_other_cards(&mut self, cx: &mut Context<Self>) {
        self.leave_popovers(cx);
        self.close_footnote();
        let own = self.pointer.own_card.take();
        if own != Some(OwnCard::Text) {
            self.close_text_panel();
        }
        if own != Some(OwnCard::GoToPage) {
            self.close_go_to_page();
        }
        cx.notify();
    }

    fn close_menus(&mut self) -> bool {
        let listen = self.popovers.listen_menu.take().is_some();
        let turn = std::mem::take(&mut self.panels.turn_menu);
        listen || turn
    }

    pub(super) fn close_text_panel(&mut self) -> bool {
        self.reset_text_panel();
        if self.panels.panel == Some(ReaderPanel::Settings) {
            self.panels.panel = None;
            return true;
        }
        false
    }

    pub(super) fn close_footnote(&mut self) -> bool {
        self.popovers.footnote_ref = None;
        self.popovers.footnote.take().is_some()
    }

    pub(super) fn finish_turn(&mut self, cx: &mut Context<Self>) {
        if self.model.finish_turn() {
            self.save_position(cx);
        }
    }

    /// The system draws no frame of a window that is covered, hidden, or minimized, and the voice
    /// reads on there: this does the part of a frame that moves and stores the place.
    pub(super) fn keep_place_without_frame(&mut self, cx: &mut Context<Self>) {
        let measure = self.paint.measure.clone().map(|(_, _, _, measure)| measure);
        let (Some(geometry), Some(measure)) = (self.model.pages.geometry, measure) else {
            return;
        };
        if self.model.place.turn_is_over() {
            self.finish_turn(cx);
            cx.notify();
        }
        self.load_shown_chapters(geometry, cx);
        measure.natural.set_between_frames(true);
        self.lay_out_shown(geometry, measure.as_ref());
        measure.natural.set_between_frames(false);
        self.settle_place(geometry, cx);
    }

    fn start_turn(&mut self, direction: Direction, moves_caret: bool, cx: &mut Context<Self>) {
        if self.scrolls() {
            self.scroll_page(direction, moves_caret, cx);
            return;
        }
        self.finish_turn(cx);
        let measure = self.paint.measure.clone().map(|(_, _, _, measure)| measure);
        let measure = measure.as_deref().map(|m| m as &dyn Measure);
        let Some(to) = self.model.turn_destination(direction, measure) else {
            self.model.say_edge_of_book(direction);
            cx.notify();
            return;
        };
        self.close_footnote();
        self.close_popovers(cx);
        self.visit_chapter(to.chapter, cx);
        if self
            .model
            .begin_turn_with(to, direction, Instant::now(), moves_caret)
        {
            self.finish_turn(cx);
        }
        cx.notify();
    }

    pub fn next_page(&mut self, cx: &mut Context<Self>) {
        self.start_turn(Direction::Forward, true, cx);
    }

    pub fn previous_page(&mut self, cx: &mut Context<Self>) {
        self.start_turn(Direction::Backward, true, cx);
    }

    pub fn arrow_turn(&mut self, direction: Direction, cx: &mut Context<Self>) {
        self.start_turn(direction, !super::bars::FOCUS_SAYS_ITS_DESCRIPTION, cx);
    }

    pub(super) fn leave_pages(&mut self, cx: &mut Context<Self>) {
        self.close_text_panel();
        self.close_footnote();
        self.close_popovers(cx);
        self.tasks.settling = None;
        cx.notify();
    }

    pub fn go_to(&mut self, chapter: u32, offset: u32, cx: &mut Context<Self>) {
        self.go_to_spot(Spot::text(chapter, offset), cx);
    }

    pub(super) fn go_to_spot(&mut self, to: Spot, cx: &mut Context<Self>) {
        self.leave_pages(cx);
        self.model.go_to_spot(to);
        self.visit_chapter(to.chapter, cx);
    }

    /// The first character of the note, not `offset`: the rule and the start of the `aside` can end
    /// the page before.
    pub fn go_to_note(&mut self, chapter: u32, offset: u32, cx: &mut Context<Self>) {
        let caret = self
            .model
            .pages
            .chapters
            .get(&chapter)
            .map_or(offset, |render| {
                ryn_view::reader::place::text_start_at(render, offset)
            });
        self.jump_from_link(chapter, caret, cx);
        self.model.wash_note(chapter, caret);
        self.note.focus_pages = true;
    }

    pub(super) fn save_position(&mut self, cx: &mut Context<Self>) {
        if let Some(request) = self.model.save_position_request() {
            self.store_position(request, cx);
        }
    }

    pub(super) fn store_position(&mut self, request: PositionRequest, cx: &mut Context<Self>) {
        let position = request.position.clone();
        let turn = self.model.place.order.next();
        let stored = turn.clone();
        self.call(
            already_said,
            cx,
            move |backend| turn.store(|| ryn_view::reader::place::save_position(backend, &request)),
            move |view, (), _| {
                if stored.is_newest() {
                    view.model.position_stored(&position);
                }
            },
        );
    }

    pub(super) fn update_time_left(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.model.time_left_request() else {
            return;
        };
        self.call_result(
            cx,
            move |backend| ryn_view::reader::place::update_time_left(backend, request),
            |view, (left, position), _| {
                view.model.place.apply_time_left(left, &position);
                true
            },
        );
    }

    /// Without a store: the window where the user chose them stores them.
    pub(crate) fn use_settings(&mut self, settings: ReaderSettings, cx: &mut Context<Self>) {
        self.model.use_settings(settings);
        if settings.view == ReadingView::Scroll {
            self.panels.turn_menu = false;
        }
        cx.notify();
    }

    pub fn set_settings(&mut self, settings: ReaderSettings, cx: &mut Context<Self>) {
        self.use_settings(settings, cx);
        let turn = crate::shared::store_orders(cx).reader.next();
        self.store(
            already_said,
            cx,
            Touched::default(),
            move |backend| turn.store(|| ryn_view::reader::place::set_settings(backend, settings)),
            |_, (), _| {},
        );
    }

    pub fn toggle_panel(&mut self, panel: ReaderPanel, cx: &mut Context<Self>) {
        self.reset_text_panel();
        self.panels.panel = if self.panels.panel == Some(panel) {
            None
        } else {
            if self.leave_popovers(cx) {
                self.note.focus_pages = true;
            }
            Some(panel)
        };
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.store_typed_note(cx) {
            self.note.focus_pages = true;
            cx.notify();
        } else if !self.close_open(cx) {
            self.close_book(cx);
        }
    }

    pub(super) fn leave_note(&mut self, cx: &mut Context<Self>) {
        self.escape_open(cx);
    }

    fn escape_open(&mut self, cx: &mut Context<Self>) -> bool {
        let edited = self.model.edited_highlight();
        let closed = self.close_open(cx);
        if let Some(id) = edited.filter(|_| self.model.marks.popover.is_none()) {
            self.model.forget_unsaved_note(&id);
        }
        closed
    }

    pub fn leave_bar(&mut self, cx: &mut Context<Self>) {
        if !self.escape_open(cx) {
            self.note.focus_pages = true;
            cx.notify();
        }
    }

    pub(super) fn close_open(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some((sheet, _)) = &self.popovers.voice_picker {
            sheet.update(cx, |sheet, cx| sheet.escape(cx));
            return true;
        }
        // Without `focus_pages`: the window gives the focus back to the control that opened them.
        if self.close_picture()
            || self.close_footnote()
            || self.close_menus()
            || self.close_go_to_page()
        {
            cx.notify();
            return true;
        }
        if self.popovers.listen_menu.take().is_some()
            || self.drop_popovers(cx)
            || self.model.marks.selection.take().is_some()
            || self.panels.panel.take().is_some()
            || self.escape_find(cx)
            || self.close_add_menu(cx)
        {
            self.note.focus_pages = true;
            cx.notify();
            return true;
        }
        false
    }

    pub fn close_book(&mut self, cx: &mut Context<Self>) {
        let close = self.end_book(cx);
        let close = pending_close(&self.backend, close, cx);
        cx.emit(ReaderEvent::Closed(close));
    }

    pub(crate) fn close_without_library(&mut self, cx: &mut Context<Self>) {
        let close = self.end_book(cx).without_place();
        pending_close(&self.backend, close, cx);
    }

    fn end_book(&mut self, cx: &mut Context<Self>) -> BookClose {
        self.full_screen.close(cx);
        if self.model.listen.open {
            self.stop_listening(cx);
        }
        self.popovers.footnote = None;
        if let Some((sheet, _)) = self.popovers.voice_picker.take() {
            sheet.update(cx, |sheet, _| sheet.leave());
        }
        self.close_picture();
        self.panels.panel = None;
        self.take_lookup(cx);
        self.popovers.word_menu = None;
        self.popovers.selection_open = false;
        self.tasks.counting = None;
        self.tasks.load_retry = None;
        self.tasks.settling = None;
        self.tasks.edge_timer = None;
        let typed = self.note_text(cx);
        self.model.begin_close(&typed)
    }

    pub fn discard(&mut self, cx: &mut Context<Self>) {
        let (source, book) = (self.model.doc.source.clone(), self.model.doc.book.book);
        self.call(
            |reason| text!("opened-not-closed", reason = reason),
            cx,
            move |backend| ryn_view::reader::place::discard(backend, &source, book),
            |_, (), _| {},
        );
    }

    pub fn follow_link(&mut self, link: &ryn_api::LinkTarget, cx: &mut Context<Self>) {
        match LinkAction::of(link) {
            LinkAction::Footnote => self.open_footnote(link, String::new(), None, cx),
            LinkAction::GoTo { chapter, offset } => self.jump_from_link(chapter, offset, cx),
            LinkAction::Open(address) => cx.open_url(&address),
            LinkAction::Nothing => {}
        }
    }

    pub(super) fn jump_from_link(&mut self, chapter: u32, offset: u32, cx: &mut Context<Self>) {
        if let Some(kept) = self.keep_place(chapter, offset, cx) {
            self.model.say(kept);
        }
        self.go_to(chapter, offset, cx);
        self.model.place.a11y_caret = Some((chapter, offset));
    }

    pub fn percent(&self) -> u64 {
        self.model.percent()
    }

    pub fn page_line(&self) -> Option<String> {
        self.model.page_line()
    }
}

#[cfg(test)]
#[path = "place_close_after_store_tests.rs"]
mod close_after_store_tests;
