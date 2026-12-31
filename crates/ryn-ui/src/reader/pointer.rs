use ryn_view::reader::click::{ClickHits, ClickTarget, LinkHit};
use ryn_view::reader::unsaved::NoteStore;

use super::*;

impl ReaderView {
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
        self.offset_beside(
            window,
            gpui::point(px(x), px(y.clamp(top, top + height - 1.0))),
        )
    }

    fn offset_beside(&self, window: &Window, position: gpui::Point<gpui::Pixels>) -> Option<u32> {
        let (shown, x, y) = self.page_point(position)?;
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

    /// An empty line has no word for a menu, but it can be inside a selection or a highlight.
    fn marked_empty_line_under(&self, position: gpui::Point<gpui::Pixels>) -> Option<u32> {
        if self.model.place.turn.is_some() {
            return None;
        }
        let (shown, x, y) = self.page_point(position)?;
        let offset = layout::empty_line_at(&shown.page, x, y)?;
        let highlight = self.model.pages.highlight_at(shown.chapter, offset);
        (highlight.is_some() || self.model.kept_selection(offset, false).is_some())
            .then_some(offset)
    }

    pub(super) fn close_popovers(&mut self, cx: &mut Context<Self>) -> bool {
        let typed = self.store_typed_note(cx);
        self.drop_popovers(cx) || typed
    }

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

    /// Does not store the text of the note editor.
    pub(super) fn drop_popovers(&mut self, cx: &mut Context<Self>) -> bool {
        self.pointer.press_serial += 1;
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

    /// Not an end of the note by the user: a highlight that "Add note" made stays also without a
    /// text.
    pub(super) fn leave_popovers(&mut self, cx: &mut Context<Self>) -> bool {
        let popover = self.model.marks.popover.is_some();
        let typed = self.note_text(cx);
        if let Some(note) = self.model.leave_popover(&typed) {
            self.store_kept_note(note, cx);
        }
        let closed = self.drop_popovers(cx) || popover;
        self.model.marks.end_selection();
        closed
    }

    pub fn mouse_down(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model.place.note_wash.take().is_some() {
            cx.notify();
        }
        let page_entry = self.close_go_to_page();
        if self.close_footnote() || self.close_text_panel() {
            self.model.marks.end_selection();
            cx.notify();
            return;
        }
        let dismissed = self.close_popovers(cx) || page_entry;
        self.press_chapter(position);
        let (offset, drag_from) = if self.model.place.turn.is_none() {
            let offset = self.offset_under(window, position);
            let beside = || self.offset_beside(window, position);
            (offset, offset.or_else(beside))
        } else {
            (None, None)
        };
        let character = self.character_under(window, position);
        self.model.marks.end_selection();
        self.pointer.press_serial += 1;
        let serial = self.pointer.press_serial;
        self.pointer.press = Some(Press {
            at: position,
            pointer: position,
            offset,
            drag_from,
            character,
            in_line: self
                .page_point(position)
                .is_some_and(|(shown, x, y)| layout::in_line(&shown.page, x, y)),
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

    fn press_chapter(&mut self, position: gpui::Point<gpui::Pixels>) {
        if self.scrolls() {
            self.model.place.pressed_chapter =
                self.page_point(position).map(|(shown, _, _)| shown.chapter);
        }
    }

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
        if self.pointer.press_serial == serial {
            self.look_up(character, cx);
        }
    }

    pub fn secondary_down(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_go_to_page();
        self.close_footnote();
        self.close_text_panel();
        self.pointer.press = None;
        let selected_in = self.text_chapter();
        self.press_chapter(position);
        if self.text_chapter() != selected_in {
            self.model.marks.end_selection();
        }
        let character = self
            .character_under(window, position)
            .or_else(|| self.marked_empty_line_under(position));
        match character {
            Some(character) => {
                let at = (f32::from(position.x), f32::from(position.y));
                self.open_word_menu_at(character, at, cx);
            }
            None => {
                self.close_popovers(cx);
                self.model.marks.end_selection();
            }
        }
        cx.notify();
    }

    pub fn mouse_move(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.drag_picture(position, cx) {
            return;
        }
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
            moved: true,
            ..press
        });
        if press.drag_from.is_none() {
            return;
        }
        self.select_to(position, window, cx);
        self.follow_edge(window, cx);
    }

    pub(crate) fn select_to(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(press) = self.pointer.press else {
            return;
        };
        let (Some(from), Some(to)) = (press.drag_from, self.drag_offset(window, position)) else {
            return;
        };
        self.pointer.press = Some(Press {
            held: false,
            ..press
        });
        self.take_lookup(cx);
        let chapter = self.text_chapter();
        self.model.select_drag(chapter, press.character, from, to);
        cx.notify();
    }

    pub fn mouse_up(
        &mut self,
        position: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.release(position, 1, window, cx);
    }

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
        if press.moved && !press.held {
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
        let picture = (!turning)
            .then(|| self.page_point(position))
            .flatten()
            .and_then(|(shown, x, y)| layout::large_picture_at(&shown.page, x, y));
        let hits = ClickHits {
            note_mark: (!turning)
                .then(|| self.note_mark_at(window, position))
                .flatten(),
            character: press.character,
            offset: press.offset.filter(|_| press.in_line),
            link,
            picture,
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
            ClickTarget::Picture(picture) => self.open_picture(picture, cx),
            ClickTarget::Turn(Direction::Backward) => self.previous_page(cx),
            ClickTarget::Turn(Direction::Forward) => self.next_page(cx),
            ClickTarget::Nothing => {}
        }
    }

    pub(super) fn hover(&mut self, position: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        let on_page = self.model.place.turn.is_none() && self.popovers.picture.open.is_none();
        let address = on_page
            .then(|| self.page_point(position))
            .flatten()
            .and_then(|(shown, x, y)| layout::link_at(&shown.page, x, y)?.web.clone());
        if address != self.pointer.hover_address {
            self.pointer.hover_address = address;
            cx.notify();
        }
    }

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

    pub(crate) fn text_chapter(&self) -> u32 {
        self.model.place.text_chapter()
    }

    pub fn scrolls(&self) -> bool {
        self.model.scrolls()
    }

    pub fn scroll(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        if self.scrolls() {
            let dy = match event.delta {
                ScrollDelta::Pixels(p) => f32::from(p.y),
                ScrollDelta::Lines(l) => l.y * self.line_height(),
            };
            self.scroll_by(-dy, cx);
            return;
        }
        let scroll = scroll_step(event, cx);
        let direction = ryn_api::ReadingDirection::LeftToRight;
        match self.pointer.swipe.add(scroll, direction) {
            Some(step) if step > 0 => self.next_page(cx),
            Some(_) => self.previous_page(cx),
            None => {}
        }
    }
}

pub(crate) fn scroll_step(event: &ScrollWheelEvent, cx: &App) -> turn::Scroll {
    turn::Scroll {
        by: match event.delta {
            ScrollDelta::Pixels(p) => turn::ScrollBy::Pixels(f32::from(p.x), f32::from(p.y)),
            // A trackpad of macOS scrolls by pixels, and a quick wheel by parts of a line.
            ScrollDelta::Lines(l) if cfg!(target_os = "macos") => turn::ScrollBy::Notches(l.x, l.y),
            ScrollDelta::Lines(l) => turn::ScrollBy::Lines(l.x, l.y),
        },
        phase: match event.touch_phase {
            TouchPhase::Started => turn::ScrollPhase::Started,
            TouchPhase::Moved => turn::ScrollPhase::Moved,
            TouchPhase::Ended => turn::ScrollPhase::Ended,
        },
        at: cx.background_executor().now(),
    }
}
