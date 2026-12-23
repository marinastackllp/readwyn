//! The place of the reader in the book on the desktop: the page turn, the saved reading
//! position, and the steps that close the book, a panel, or a footnote.
//! `ryn_view::reader::place` holds the rules.

use ryn_view::reader::place::{BookClose, LinkAction, PositionRequest};

use super::*;

/// The close for the event of a book that closed. The window takes it: it stores the place and
/// ends the reading, then lists the library, so the list reads what the close wrote
/// (`ryn_view::library::actions::refresh_after_close`). A window that replaced the reader
/// before the event came does not take it: it then runs here.
pub(crate) fn pending_close(
    backend: &Arc<dyn Backend>,
    close: BookClose,
    cx: &App,
) -> PendingClose {
    let pending = Arc::new(parking_lot::Mutex::new(Some(close)));
    let (left, backend) = (pending.clone(), backend.clone());
    cx.spawn(async move |cx| {
        let left = left.lock().take();
        if let Some(close) = left {
            let note = close.note.clone();
            cx.background_executor()
                .spawn(async move {
                    ryn_view::reader::place::finish_close(backend.as_ref(), &close);
                })
                .await;
            if let Some(note) = note {
                let _ = cx.update(|cx| crate::shared::publish_note_failure(&note, cx));
            }
        }
    })
    .detach();
    pending
}

impl ReaderView {
    /// The chapters whose pages and whose render trees the reader keeps.
    pub fn kept_chapters(&self) -> (usize, usize) {
        self.model.pages.kept_chapters()
    }

    /// True when the spread shows its pages: its chapter is laid out up to the spread,
    /// and no place waits to be found.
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

    /// The window position of the text column of page `index` (0 or 1) of the spread,
    /// for a window that is `window_width` wide.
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

    /// How far the text of the footnote popover goes past its box: 0 if it fits.
    pub fn footnote_overflow(&self) -> f32 {
        f32::from(self.popovers.footnote_scroll.max_offset().height)
    }

    /// Opens the first footnote reference of the spread at its reference, as a click on
    /// it does, for captures. False if the spread has none.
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

    /// Scrolls the footnote popover to the end of its text, for captures.
    pub fn scroll_footnote_to_end(&self) {
        self.popovers.footnote_scroll.scroll_to_bottom();
    }

    /// The scroll of the body of the lookup popover: 0 at the top, negative below.
    pub fn lookup_scroll_y(&self) -> f32 {
        self.popovers.lookup_measure.scroll_y()
    }

    /// Scrolls the body of the lookup popover to its end, for captures.
    pub fn scroll_lookup_to_end(&self) {
        self.popovers.lookup_measure.scroll_to_end();
    }

    pub fn turning(&self) -> Option<PageTurn> {
        self.model.place.turning()
    }

    /// Whether a curl turn waits for the pictures of its sheet: it starts its clock when
    /// they arrive (`prepare_sheets`). False without a turn and for a turn of no pictures.
    pub fn turn_waits_for_pictures(&self) -> bool {
        self.model
            .place
            .turn
            .is_some_and(|turn| CurlStyle::of(turn.kind).is_some() && !self.sheets_ready(&turn))
    }

    pub fn at_last_spread(&self) -> bool {
        self.model.at_last_spread()
    }

    /// Closes the footnote, the Text panel, the popovers, and the selection, as a press
    /// on the pages does. It returns true if one of them was open.
    pub(crate) fn dismiss(&mut self, cx: &mut Context<Self>) -> bool {
        // A menu of the player bar or of the Text panel closes alone: Escape in it
        // (`ui::CloseMenu`) leaves the bar and the panel open, and the focus goes back to
        // its button.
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

    /// Closes the menu of the player bar (the speed or the voice) and the menu of the page
    /// turn in the Text panel. It returns true if one was open.
    fn close_menus(&mut self) -> bool {
        let listen = self.popovers.listen_menu.take().is_some();
        let turn = std::mem::take(&mut self.panels.turn_menu);
        listen || turn
    }

    /// Closes the Text panel. It returns true if it was open.
    pub(super) fn close_text_panel(&mut self) -> bool {
        self.reset_text_panel();
        if self.panels.panel == Some(ReaderPanel::Settings) {
            self.panels.panel = None;
            return true;
        }
        false
    }

    /// Closes the footnote popover. It returns true if it was open.
    pub(super) fn close_footnote(&mut self) -> bool {
        self.popovers.footnote_ref = None;
        self.popovers.footnote.take().is_some()
    }

    pub(super) fn finish_turn(&mut self, cx: &mut Context<Self>) {
        if self.model.finish_turn() {
            self.save_position(cx);
        }
    }

    /// Turns the page in `direction`. With `moves_caret` false, the caret of the screen
    /// reader stays where it is (`ReaderModel::begin_turn_with`).
    fn start_turn(&mut self, direction: Direction, moves_caret: bool, cx: &mut Context<Self>) {
        if self.scrolls() {
            self.scroll_page(direction, cx);
            return;
        }
        self.finish_turn(cx);
        // The measure of the last render lays out the next spread.
        let measure = self.paint.measure.clone().map(|(_, _, _, measure)| measure);
        let measure = measure.as_deref().map(|m| m as &dyn Measure);
        let Some(to) = self.model.turn_destination(direction, measure) else {
            // At an end of the book a screen reader hears it (`ReaderModel::say_edge_of_book`).
            self.model.say_edge_of_book(direction);
            cx.notify();
            return;
        };
        // The popovers belong to the spread that goes; the speech of the lookup stops
        // with it.
        self.close_popovers(cx);
        self.load_chapter(to.chapter, cx);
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

    /// A turn with → or ← on Linux (`NextPageByArrow`, `PreviousPageByArrow`): the caret of
    /// the screen reader stays where it is. Orca says one character for a caret move after
    /// these keys, so a moved caret gives a stray letter after each turn. The owner decided
    /// this on 2026-12-02. The caret keys then go on from the start of the new spread.
    pub fn arrow_turn(&mut self, direction: Direction, cx: &mut Context<Self>) {
        self.start_turn(direction, !super::bars::FOCUS_SAYS_ITS_DESCRIPTION, cx);
    }

    /// Shows the spread that holds `offset` in `chapter`, without an animation. The
    /// Text panel closes; the docked contents panel stays.
    pub fn go_to(&mut self, chapter: u32, offset: u32, cx: &mut Context<Self>) {
        self.close_text_panel();
        self.close_footnote();
        self.close_popovers(cx);
        self.tasks.settling = None;
        self.model.go_to(chapter, offset);
        self.load_chapter(chapter, cx);
        cx.notify();
    }

    /// "Go to the note" of the footnote popover: the reader shows the note that the chapter
    /// prints at `offset` of `chapter` (`ReaderFootnoteEnd.dc.html`). The reading position
    /// goes to the first character of the note, as for another link: the rule and the start
    /// of the `aside` can end the page before the page of the note. The page takes the
    /// focus with the caret of the screen reader there: Orca reads the note, not the top of
    /// the page. The note has the accent wash until the page turns, the reader jumps, or a
    /// click on the page (`.fnote.go`). The place before it is kept, as for a link inside
    /// the book (`jump_from_link`): the footer offers "Back to p. 196".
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

    /// Stores the reading position of the current spread, if it changed. Private
    /// reading stores nothing.
    pub(super) fn save_position(&mut self, cx: &mut Context<Self>) {
        if let Some(request) = self.model.save_position_request() {
            self.store_position(request, cx);
        }
    }

    fn store_position(&mut self, request: PositionRequest, cx: &mut Context<Self>) {
        let position = request.position.clone();
        self.call(
            cx,
            move |backend| ryn_view::reader::place::save_position(backend, &request),
            move |view, (), _| view.model.position_stored(&position),
        );
    }

    /// Asks the backend for the time left from the current spread, once for each new
    /// spread. Private reading asks for none: the footer names the saved place.
    pub(super) fn update_time_left(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.model.time_left_request() else {
            return;
        };
        self.call(
            cx,
            move |backend| ryn_view::reader::place::update_time_left(backend, request),
            |view, (left, position), _| view.model.place.apply_time_left(left, &position),
        );
    }

    pub fn set_settings(&mut self, settings: ReaderSettings, cx: &mut Context<Self>) {
        self.model.use_settings(settings);
        if settings.view == ReadingView::Scroll {
            self.panels.turn_menu = false;
        }
        self.call(
            cx,
            move |backend| ryn_view::reader::place::set_settings(backend, settings),
            |_, (), _| {},
        );
        cx.notify();
    }

    /// Opens `panel`, or closes it if it is open. A panel that opens closes the bar of a
    /// highlight or of a selection: the pages move, and the panel covers a part of them.
    pub fn toggle_panel(&mut self, panel: ReaderPanel, cx: &mut Context<Self>) {
        self.reset_text_panel();
        self.panels.panel = if self.panels.panel == Some(panel) {
            None
        } else {
            // The bar can hold the focus. The page takes it, unless the panel does.
            if self.leave_popovers(cx) {
                self.note.focus_pages = true;
            }
            Some(panel)
        };
        cx.notify();
    }

    /// Closes the open popover or panel. If none is open, closes the book. A text that the
    /// user typed in the note editor is stored: "Close the Book" of the menu and Back come
    /// here. Escape in the note editor is [`Self::leave_note`].
    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.store_typed_note(cx) {
            self.note.focus_pages = true;
            cx.notify();
        } else if !self.close_open(cx) {
            self.close_book(cx);
        }
    }

    /// Escape while the note editor is open (`super::LeaveNote`): it closes what is open and
    /// drops the typed text, as Cancel does.
    pub(super) fn leave_note(&mut self, cx: &mut Context<Self>) {
        self.escape_open(cx);
    }

    /// [`Self::close_open`] for Escape: if it closes the note editor, a text whose store failed
    /// goes too.
    fn escape_open(&mut self, cx: &mut Context<Self>) -> bool {
        let edited = self.model.edited_highlight();
        let closed = self.close_open(cx);
        if let Some(id) = edited.filter(|_| self.model.marks.popover.is_none()) {
            self.model.forget_unsaved_note(&id);
        }
        closed
    }

    /// Escape on a control of a bar (`super::LeaveBar`): it closes what is open, as
    /// [`Self::close`] does, else the page takes the focus. The book stays open: only
    /// Escape on the page closes it, so that Escape on a button of the bar does not close
    /// the book without a word.
    pub fn leave_bar(&mut self, cx: &mut Context<Self>) {
        if !self.escape_open(cx) {
            self.note.focus_pages = true;
            cx.notify();
        }
    }

    /// Closes the part over the pages that Escape closes first: the voice picker, the
    /// footnote, a menu, a panel, a popover, the selection, the find bar, or the menu of
    /// the add. It returns false if nothing was open.
    pub(super) fn close_open(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some((sheet, _)) = &self.popovers.voice_picker {
            sheet.update(cx, |sheet, cx| sheet.escape(cx));
            return true;
        }
        // The footnote dialog is a trap: the window gives the focus back to the link that
        // opened it, or to the page.
        if self.close_footnote() || self.close_menus() {
            cx.notify();
            return true;
        }
        // The menu of a chip of the player bar (the voice or the speed) closes first.
        if self.popovers.listen_menu.take().is_some()
            || self.panels.panel.take().is_some()
            || self.drop_popovers(cx)
            || self.model.marks.selection.take().is_some()
            || self.escape_find(cx)
            || self.close_add_menu(cx)
        {
            self.note.focus_pages = true;
            cx.notify();
            return true;
        }
        false
    }

    /// Closes the book, with its popovers and panels: files dropped on the reader take
    /// the window to the library. A typed note is stored (`BookClose::note`).
    pub fn close_book(&mut self, cx: &mut Context<Self>) {
        // The window leaves the full screen that the reader made: the next book opens with
        // its bars.
        self.full_screen.close(cx);
        if self.model.listen.open {
            self.stop_listening(cx);
        }
        self.popovers.footnote = None;
        self.popovers.voice_picker = None;
        self.panels.panel = None;
        self.take_lookup(cx);
        self.popovers.word_menu = None;
        self.popovers.selection_open = false;
        self.tasks.counting = None;
        self.tasks.settling = None;
        self.tasks.edge_timer = None;
        let typed = self.note_text(cx);
        let close = self.model.begin_close(&typed);
        let close = pending_close(&self.backend, close, cx);
        cx.emit(ReaderEvent::Closed(close));
    }

    /// Closes a reader that never showed (a read in the 3D library that stopped): the core
    /// releases the book, and no position is stored.
    pub fn discard(&mut self, cx: &mut Context<Self>) {
        let (source, book) = (self.model.doc.source.clone(), self.model.doc.book.book);
        self.call(
            cx,
            move |backend| ryn_view::reader::place::discard(backend, &source, book),
            |_, (), _| {},
        );
    }

    /// Opens the footnote popover, follows a link inside the book, or has the system open
    /// the address of a link that leaves the book. A link inside the book keeps the place
    /// before it, as a search does: the footer offers "Back to p. 196". The system opens
    /// an address: the browser for `http:` and `https:`, the mail app for `mailto:`.
    /// Nothing asks before: a book is a file that the user chose, and the footer shows
    /// the address before the click (`ReaderModel::footer_end_text`).
    pub fn follow_link(&mut self, link: &ryn_api::LinkTarget, cx: &mut Context<Self>) {
        match LinkAction::of(link) {
            LinkAction::Footnote => self.open_footnote(link, String::new(), None, cx),
            LinkAction::GoTo { chapter, offset } => self.jump_from_link(chapter, offset, cx),
            LinkAction::Open(address) => cx.open_url(&address),
            LinkAction::Nothing => {}
        }
    }

    /// A link inside the book and "Go to the note" of a footnote: keeps the place, then
    /// shows the target. A screen reader hears that the reading place stays
    /// (`ReaderView::keep_place`). The caret of the screen reader goes to the target: when
    /// the page takes the focus, Orca reads the line of the target, not the top of the
    /// page.
    pub(super) fn jump_from_link(&mut self, chapter: u32, offset: u32, cx: &mut Context<Self>) {
        if let Some(kept) = self.keep_place(chapter, offset) {
            self.model.say(kept);
        }
        self.go_to(chapter, offset, cx);
        self.model.place.a11y_caret = Some((chapter, offset));
    }

    /// The progress in the book, in whole percent: the share of the text before the
    /// current spread.
    pub fn percent(&self) -> u64 {
        self.model.percent()
    }

    /// The page under the pages: the number of the first page of the spread in the book,
    /// and the pages of the book.
    pub fn page_line(&self) -> Option<String> {
        self.model.page_line()
    }
}
