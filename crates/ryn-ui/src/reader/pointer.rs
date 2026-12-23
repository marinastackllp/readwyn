//! The mouse and the trackpad on the pages: the press, the hold, the drag of a selection,
//! the release, and the scroll.

use ryn_view::reader::click::{ClickHits, ClickTarget, LinkHit};
use ryn_view::reader::unsaved::NoteStore;

use super::*;

impl ReaderView {
    /// A click on the pages: a mouse press and release at one point.
    pub fn click(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.mouse_down(event.position, window, cx);
        self.release(event.position, event.click_count, window, cx);
    }

    fn offset_under(&self, window: &Window, position: gpui::Point<gpui::Pixels>) -> Option<u32> {
        let (shown, x, y) = self.page_point(position)?;
        let measure = self.page_measure(window);
        let offset = layout::offset_at(&shown.page, x, y, &measure)?;
        Some(self.model.in_text_chapter(shown.chapter, offset))
    }

    /// The canonical-text offset that a drag reaches at a window position. In the view
    /// Scroll a pointer outside the column counts at its nearest line in the view, and past
    /// an edge with no more column in the chapter it reaches the end of the chapter.
    fn drag_offset(&self, window: &Window, position: gpui::Point<gpui::Pixels>) -> Option<u32> {
        let Some(geometry) = self.model.pages.geometry.filter(|g| g.scroll) else {
            return self.offset_under(window, position);
        };
        let (top, height) = (self.bars_room().0, geometry.view_height);
        let y = f32::from(position.y);
        if let Some(end) = self.model.scroll_drag_end(y, top, height) {
            return Some(end);
        }
        let x =
            f32::from(position.x).clamp(geometry.left, geometry.left + geometry.page_width - 1.0);
        let held = gpui::point(px(x), px(y.clamp(top, top + height - 1.0)));
        let (shown, x, y) = self.page_point(held)?;
        let measure = self.page_measure(window);
        let offset = layout::offset_near(&shown.page, x, y, &measure)?;
        Some(self.model.in_text_chapter(shown.chapter, offset))
    }

    fn character_under(&self, window: &Window, position: gpui::Point<gpui::Pixels>) -> Option<u32> {
        if self.model.place.turn.is_some() {
            return None;
        }
        let (shown, x, y) = self.page_point(position)?;
        let measure = self.page_measure(window);
        layout::char_at(&shown.page, x, y, &measure)
    }

    /// Closes the popovers and the menu. It returns true if one was open. The selection
    /// ends with its popover or its menu. A text that the user typed in the note editor is
    /// stored. Without a text, the editor of a new note closes as Cancel does: the highlight
    /// that "Add note" made for it goes too.
    pub(super) fn close_popovers(&mut self, cx: &mut Context<Self>) -> bool {
        let typed = self.store_typed_note(cx);
        self.drop_popovers(cx) || typed
    }

    /// Stores the text of the note editor and closes it, if the user typed one
    /// (`ReaderModel::take_typed_note`). It returns false if there is nothing to store.
    pub(super) fn store_typed_note(&mut self, cx: &mut Context<Self>) -> bool {
        let typed = self.note_text(cx);
        let Some(note) = self.model.take_typed_note(&typed) else {
            return false;
        };
        self.store_kept_note(note, cx);
        true
    }

    fn store_kept_note(&mut self, note: NoteStore, cx: &mut Context<Self>) {
        self.store_note(note, text!("reader-note-saved"), cx, |_, _, _| {});
    }

    /// Closes the popovers as [`Self::close_popovers`] does, but does not store the text of the
    /// note editor. Escape also drops a text whose store failed (`Self::escape_open`).
    pub(super) fn drop_popovers(&mut self, cx: &mut Context<Self>) -> bool {
        let popover = self.model.marks.popover.is_some();
        if let Some(id) = self.model.marks.close_popover() {
            self.delete_highlight_id(id, cx);
        }
        let lookup = self.take_lookup(cx).is_some();
        let menu = self.popovers.word_menu.take().is_some();
        let selected = std::mem::take(&mut self.popovers.selection_open);
        if menu || selected {
            self.model.marks.selection = None;
        }
        popover || lookup || menu || selected
    }

    /// Closes the popovers as [`Self::close_popovers`] does, for a cause that is no end of
    /// the note by the user: a highlight that "Add note" made stays also without a text
    /// (`ReaderModel::leave_popover`).
    pub(super) fn leave_popovers(&mut self, cx: &mut Context<Self>) -> bool {
        let popover = self.model.marks.popover.is_some();
        let typed = self.note_text(cx);
        if let Some(note) = self.model.leave_popover(&typed) {
            self.store_kept_note(note, cx);
        }
        self.drop_popovers(cx) || popover
    }

    /// A press of the mouse button on the pages starts a selection. Held still, it
    /// looks up the word under the pointer.
    pub fn mouse_down(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A click on the page ends the wash of the note that "Go to the note" reached
        // (`ReaderFootnoteEnd.dc.html`).
        if self.model.place.note_wash.take().is_some() {
            cx.notify();
        }
        // The docked contents panel stays open; the footnote and the Text panel close.
        if self.close_footnote() || self.close_text_panel() {
            self.model.marks.selection = None;
            cx.notify();
            return;
        }
        // A press closes a popover and can still start a selection or a lookup.
        let dismissed = self.close_popovers(cx);
        self.press_chapter(position);
        let offset = if self.model.place.turn.is_none() {
            self.offset_under(window, position)
        } else {
            None
        };
        let character = self.character_under(window, position);
        self.model.marks.selection = None;
        self.pointer.press_serial += 1;
        let serial = self.pointer.press_serial;
        self.pointer.press = Some(Press {
            at: position,
            pointer: position,
            offset,
            character,
            serial,
            moved: false,
            dismissed,
            held: false,
        });
        if character.is_some() {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(HOLD).await;
                let _ = this.update(cx, |view, cx| view.hold(serial, cx));
            })
            .detach();
        }
        cx.notify();
    }

    /// The view Scroll: the text of a press belongs to the chapter under it.
    fn press_chapter(&mut self, position: gpui::Point<gpui::Pixels>) {
        if self.scrolls() {
            self.model.place.pressed_chapter =
                self.page_point(position).map(|(shown, _, _)| shown.chapter);
        }
    }

    /// The press `serial` was held still: look up the word under it. The popover opens
    /// while the button is still down.
    fn hold(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(press) = &mut self.pointer.press else {
            return;
        };
        if press.serial != serial || press.moved {
            return;
        }
        let Some(character) = press.character else {
            return;
        };
        press.held = true;
        self.look_up(character, cx);
    }

    /// A press of the secondary button on the pages: the right-click menu of the
    /// selection, the highlight, or the word under the pointer. On white space, a margin
    /// or an image it only closes what is open.
    pub fn secondary_down(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_footnote();
        self.close_text_panel();
        self.pointer.press = None;
        self.press_chapter(position);
        match self.character_under(window, position) {
            Some(character) => {
                let at = (f32::from(position.x), f32::from(position.y));
                self.open_word_menu_at(character, at, cx);
            }
            None => {
                self.close_popovers(cx);
                self.model.marks.selection = None;
            }
        }
        cx.notify();
    }

    /// A move with the button down selects from the press to the pointer. A move of
    /// 4 px or more makes the press a drag, also after a hold opened the lookup: the
    /// popover closes and the selection starts at the pressed word.
    pub fn mouse_move(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(press) = self.pointer.press else {
            return;
        };
        let distance = (f32::from(position.x) - f32::from(press.at.x)).abs()
            + (f32::from(position.y) - f32::from(press.at.y)).abs();
        if distance < DRAG_DISTANCE && !press.moved {
            return;
        }
        self.pointer.press = Some(Press {
            pointer: position,
            ..press
        });
        self.select_to(position, window, cx);
        self.follow_edge(window, cx);
    }

    /// Selects from the press to `position`. The press becomes a drag.
    pub(crate) fn select_to(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(press) = self.pointer.press else {
            return;
        };
        let (Some(from), Some(to)) = (press.offset, self.drag_offset(window, position)) else {
            return;
        };
        self.pointer.press = Some(Press {
            moved: true,
            held: false,
            ..press
        });
        self.take_lookup(cx);
        let chapter = self.text_chapter();
        self.model.select_drag(chapter, press.character, from, to);
        cx.notify();
    }

    /// The release of the button: after a drag, the selection popover opens under the
    /// selection. After a hold, nothing else happens. A click opens a highlight, follows
    /// a link, or turns the page.
    pub fn mouse_up(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.release(position, 1, window, cx);
    }

    /// The release of the button as [`ReaderView::mouse_up`], with the count of the click:
    /// the second click of a double-click does not turn the page.
    pub fn release(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        click_count: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.tasks.edge_timer = None;
        let Some(press) = self.pointer.press.take() else {
            return;
        };
        if press.moved {
            self.popovers.selection_open = self.model.marks.selection.is_some();
            cx.notify();
            return;
        }
        if press.dismissed || press.held {
            cx.notify();
            return;
        }
        let turning = self.model.place.turn.is_some();
        let link = (!turning)
            .then(|| self.page_point(position))
            .flatten()
            .and_then(|(shown, page_x, page_y)| {
                let link = layout::link_at(&shown.page, page_x, page_y)?.clone();
                Some(LinkHit {
                    link,
                    reference: layout::link_reference_at(&shown.page, page_x, page_y),
                    page_point: (page_x, page_y),
                })
            });
        let hits = ClickHits {
            note_mark: (!turning)
                .then(|| self.note_mark_at(window, position))
                .flatten(),
            character: press.character,
            offset: press.offset,
            link,
            at: (f32::from(position.x), f32::from(position.y)),
            area_width: f32::from(window.viewport_size().width),
            click_count,
        };
        match self.model.click_target(hits) {
            ClickTarget::NoteMark(highlight) | ClickTarget::Highlight(highlight) => {
                self.open_highlight(&highlight, cx);
            }
            ClickTarget::Footnote { link, label, at } => {
                self.open_footnote(&link, label, Some(at), cx);
            }
            ClickTarget::Link(link) => self.follow_link(&link, cx),
            ClickTarget::Turn(Direction::Backward) => self.previous_page(cx),
            ClickTarget::Turn(Direction::Forward) => self.next_page(cx),
            ClickTarget::Nothing => {}
        }
    }

    /// A move of the pointer without a press: the footer shows the address of the link
    /// that leaves the book under it.
    pub(super) fn hover(&mut self, position: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        let address = (self.model.place.turn.is_none())
            .then(|| self.page_point(position))
            .flatten()
            .and_then(|(shown, x, y)| layout::link_at(&shown.page, x, y)?.web.clone());
        if address != self.pointer.hover_address {
            self.pointer.hover_address = address;
            cx.notify();
        }
    }

    /// The page that shows under a window position, and the position in the page's text
    /// column.
    fn page_point(&self, position: gpui::Point<gpui::Pixels>) -> Option<(ShownPage, f32, f32)> {
        let geometry = self.model.pages.geometry?;
        let (x, y) = (f32::from(position.x), f32::from(position.y));
        self.shown_pages().into_iter().find_map(|shown| {
            let page_left = shown.left - geometry.margin_x;
            if x < page_left || x >= page_left + geometry.page_width || y >= shown.bottom {
                return None;
            }
            let (left, top) = (shown.left, shown.top);
            Some((shown, x - left, y - top))
        })
    }

    /// The pages that show: the pages of the spread, or the pages of the column in the
    /// view.
    pub(crate) fn shown_pages(&self) -> Vec<ShownPage> {
        let Some(geometry) = self.model.pages.geometry else {
            return Vec::new();
        };
        if geometry.scroll {
            let left = geometry.left + geometry.margin_x;
            let area_top = self.bars_room().0;
            let strips =
                self.model
                    .column()
                    .shown(self.model.column_place(), geometry.view_height, 0.0);
            return strips
                .into_iter()
                .filter_map(|strip| {
                    let page = self
                        .model
                        .pages
                        .layouts
                        .get(&strip.chapter)?
                        .pages
                        .get(strip.page)?;
                    Some(ShownPage {
                        chapter: strip.chapter,
                        page: page.clone(),
                        left,
                        top: area_top + strip.text_top(),
                        bottom: area_top + strip.top + strip.height,
                    })
                })
                .collect();
        }
        self.model
            .spread_layout_pages()
            .into_iter()
            .filter_map(|(index, page)| {
                let (left, top) = self.text_origin(0.0, index)?;
                Some(ShownPage {
                    chapter: self.model.place.spread.chapter,
                    page: page.clone(),
                    left,
                    top,
                    bottom: f32::INFINITY,
                })
            })
            .collect()
    }

    /// The chapter that the selection, the popovers, and the menu belong to.
    pub(crate) fn text_chapter(&self) -> u32 {
        self.model.place.text_chapter()
    }

    pub fn scrolls(&self) -> bool {
        self.model.scrolls()
    }

    /// A trackpad swipe or a scroll turns one page per gesture.
    pub fn scroll(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        if self.scrolls() {
            let dy = match event.delta {
                ScrollDelta::Pixels(p) => f32::from(p.y),
                ScrollDelta::Lines(l) => l.y * self.line_height(),
            };
            self.scroll_by(-dy, cx);
            return;
        }
        let (dx, dy) = match event.delta {
            ScrollDelta::Pixels(p) => (f32::from(p.x), f32::from(p.y)),
            ScrollDelta::Lines(l) => (l.x * turn::SWIPE_DISTANCE, l.y * turn::SWIPE_DISTANCE),
        };
        let started = matches!(event.touch_phase, TouchPhase::Started);
        let ended = matches!(event.touch_phase, TouchPhase::Ended)
            || matches!(event.delta, ScrollDelta::Lines(_));
        match self.pointer.swipe.add(
            dx,
            dy,
            ryn_api::ReadingDirection::LeftToRight,
            started,
            ended,
        ) {
            Some(step) if step > 0 => self.next_page(cx),
            Some(_) => self.previous_page(cx),
            None => {}
        }
    }
}
