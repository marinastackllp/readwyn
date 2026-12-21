//! The shelf navigation of the 3D library (`docs/library/3d.md`, "Shelf navigation"): the
//! arrow keys, Page Up and Page Down, L, and Return; the words for a screen reader; the
//! sound cues; the outline of the book in front; and the caption at the bottom
//! (`Library3dKeyboard.dc.html`). `ryn_library3d::layout::nav` decides the moves, and
//! `ryn_view::library3d::state` words them.

use gpui::{A11y, Live, Role};
use ryn_library3d::layout::{Edge, Move, Moved, Step, pan};

use super::cues::Cue;
use super::*;

/// The space between the spine and its outline (`.kb-out`).
const OUTLINE_GAP: f32 = 2.;
const OUTLINE: f32 = 3.;
/// With Stronger contrast: the outline, the black line inside it, and the white halo
/// outside it.
const STRONG_OUTLINE: f32 = 4.;
const STRONG_LINE: f32 = 2.;

impl Library3dView {
    /// A key of the shelf navigation. False if `key` is not one.
    pub(super) fn walk_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let step = match key {
            "left" => Move::Left,
            "right" => Move::Right,
            "up" => Move::Up,
            "down" => Move::Down,
            "pageup" => Move::PreviousPlace,
            "pagedown" => Move::NextPlace,
            "l" => {
                self.where_am_i(cx);
                return true;
            }
            _ => return false,
        };
        self.walk(step, cx);
        true
    }

    /// Moves to the next book, shelf, bay, or place. The first key goes to the book in
    /// front (`Library3d::book_in_front`), without a step. A key of the shelf navigation
    /// stops a glide and puts a book back. The repeats of a held arrow key move on, one
    /// book at each repeat.
    pub fn walk(&mut self, step: Move, cx: &mut Context<Self>) {
        if !self.ready_to_walk(cx) {
            return;
        }
        let (Some(library), Some(pose)) = (self.library.as_ref(), self.pose()) else {
            return;
        };
        let layout = &library.layout;
        let (from, moved) = match self.screen.cursor {
            Some(slot) => (Some(slot), layout.nav(slot, step)),
            None => {
                let Some(slot) = layout.book_in_front(&pose) else {
                    return;
                };
                (
                    None,
                    Moved {
                        slot,
                        edge: None,
                        at: layout.book_centre(slot),
                    },
                )
            }
        };
        self.arrive(from, moved, cx);
    }

    /// Moves with the shelf navigation to the book at `slot`, as if the keys went there.
    pub fn walk_to_book(&mut self, slot: usize, cx: &mut Context<Self>) {
        if !self.ready_to_walk(cx) {
            return;
        }
        let Some(library) = self.library.as_ref() else {
            return;
        };
        if slot >= library.len() {
            return;
        }
        let at = library.layout.book_centre(slot);
        self.arrive(
            None,
            Moved {
                slot,
                edge: None,
                at,
            },
            cx,
        );
    }

    /// True while the camera moves: a glide, an ease, or a fade.
    pub fn is_moving(&self) -> bool {
        self.moving.is_some()
    }

    /// Ends what the keys of the shelf navigation take over from: a glide and a book out.
    /// False if the view cannot walk now: no library, or a read at a table.
    fn ready_to_walk(&mut self, cx: &mut Context<Self>) -> bool {
        if self.library.is_none() || self.reading.is_some() || self.returning.is_some() {
            return false;
        }
        if self.moving.is_some() {
            self.stop_moving();
        }
        self.arrival = None;
        if self.screen.panel_slot.is_some() {
            self.put_back_and_lock(false, cx);
            self.focus_next = true;
        }
        true
    }

    /// The end of a move of the shelf navigation from the book `from`: the camera moves to
    /// the new book, the cue sounds, and a screen reader says the place.
    fn arrive(&mut self, from: Option<usize>, moved: Moved, cx: &mut Context<Self>) {
        let (Some(library), Some(pose)) = (self.library.as_ref(), self.pose()) else {
            return;
        };
        let layout = &library.layout;
        let location = layout.location(moved.slot);
        let note = moved.edge.and_then(|e| state::edge_note(e, &location));
        let words = state::spoken_place(&location, library.book(moved.slot), note);
        let step = (from != Some(moved.slot))
            .then(|| layout.step_to_book(pose, moved.slot, crate::a11y::less_motion(cx)));
        if let Some(edge) = moved.edge
            && crate::a11y::choices(cx).sound_cues
        {
            let cue = match edge {
                Edge::Crossed | Edge::Top | Edge::Bottom => Cue::Edge,
                Edge::Door => Cue::Door,
                Edge::RowEnd | Edge::FirstPlace | Edge::LastPlace | Edge::OneRoom => Cue::End,
            };
            self.cues.play(cue, pan(&pose, moved.at));
        }
        match step {
            Some(Step::Cut(pose)) => {
                let world = library.world();
                self.moving = None;
                self.player = Some(Player::take_over(world, pose));
            }
            Some(Step::Move(transition)) => {
                self.moving = Some(Moving {
                    transition,
                    time: 0.0,
                    then: None,
                });
            }
            None => {}
        }
        self.pointer.unlock();
        self.keys = Input::default();
        self.screen.walk_to(moved.slot);
        self.screen.say(words);
        cx.notify();
    }

    /// L: says where the user is. Without a book of the shelf navigation, the book in
    /// front becomes it, and the camera stays.
    pub fn where_am_i(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(pose)) = (self.library.as_ref(), self.pose()) else {
            return;
        };
        let Some(slot) = self
            .screen
            .cursor
            .or_else(|| library.layout.book_in_front(&pose))
        else {
            return;
        };
        let location = library.layout.location(slot);
        let words = state::spoken_place(&location, library.book(slot), None);
        self.screen.walk_to(slot);
        self.screen.say(words);
        cx.notify();
    }

    /// Return: takes out the book in front: the book of the shelf navigation; else, with
    /// the pointer locked, the book under the crosshair; with the pointer free, the book in
    /// front of the camera. The main button of the panel then has the focus.
    pub(super) fn take_out_in_front(&mut self, cx: &mut Context<Self>) {
        let (Some(library), Some(pose)) = (self.library.as_ref(), self.pose()) else {
            return;
        };
        let picked = || match library.pick(pose.eye, pose.direction()) {
            Some(Pick::Book(slot)) => Some(slot),
            _ => None,
        };
        let slot = match self.screen.cursor {
            Some(slot) => Some(slot),
            None if self.pointer.is_locked() => picked(),
            None => library.layout.book_in_front(&pose),
        };
        let Some(slot) = slot else { return };
        self.focus_panel = true;
        // A move of the camera that goes on ends first, and takes the book out there.
        if let Some(m) = &mut self.moving {
            m.then = Some(slot);
            cx.notify();
            return;
        }
        self.take_out(slot, cx);
    }

    /// Says the 3D library and its keys once, when the scene shows.
    pub(super) fn greet(&mut self) {
        if self.greeted || !self.shown() {
            return;
        }
        self.greeted = true;
        if let Some(tier) = self.screen.tier {
            // With a card over the scene, Escape first closes the card: the words say so.
            let words = if self.card().is_some() {
                state::entered_with_card(tier, self.screen.count)
            } else {
                state::entered(tier, self.screen.count)
            };
            self.screen.say(words);
        }
    }

    /// The outline round the spine of the book of the shelf navigation (`.kb-out`): 3 px
    /// of the accent line, 2 px off the spine. With Stronger contrast 4 px, with a 2 px
    /// black line inside it and a 2 px white halo outside it, so that it shows on a light
    /// spine and on a dark spine. The view projects the four corners of the spine with the
    /// camera of the frame (`Camera::project`) and draws the outline round them over the
    /// scene. It shows while the caption shows, and not while a book is out, during a read
    /// at a table, during the return from the reader, or while the search is open.
    pub(super) fn render_outline(&self, t: &Theme, strong: bool, window: &Window) -> Option<Div> {
        if !self.screen.keyboard
            || self.take.is_some()
            || self.reading.is_some()
            || self.returning.is_some()
            || self.screen.search_open
        {
            return None;
        }
        let (library, pose, slot) = (self.library.as_ref()?, self.pose()?, self.screen.cursor?);
        let size = window.viewport_size();
        let (w, h) = (f32::from(size.width), f32::from(size.height));
        if w < 1. || h < 1. {
            return None;
        }
        let book = library.layout.book_transform(slot);
        let front = book.centre + book.normal * (book.size.z / 2.0);
        let cam = camera(&pose);
        let mut lo = [f32::MAX; 2];
        let mut hi = [f32::MIN; 2];
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let p =
                front + book.right * (sx * book.size.x / 2.0) + book.up * (sy * book.size.y / 2.0);
            let [x, y] = cam.project(
                [p.x as f32, p.y as f32, p.z as f32],
                w.round() as u32,
                h.round() as u32,
            )?;
            lo = [lo[0].min(x), lo[1].min(y)];
            hi = [hi[0].max(x), hi[1].max(y)];
        }
        // Off the screen: no outline.
        if hi[0] < 0. || hi[1] < 0. || lo[0] > w || lo[1] > h {
            return None;
        }
        let ring = |out: f32, width: f32, color: u32| {
            div()
                .absolute()
                .left(px(lo[0] - out))
                .top(px(lo[1] - out))
                .w(px(hi[0] - lo[0] + 2. * out))
                .h(px(hi[1] - lo[1] + 2. * out))
                .rounded(px(3. + out))
                .border(px(width))
                .border_color(c(color))
        };
        let layer = div()
            .debug_selector(|| "library3d-outline".into())
            .a11y_hidden()
            .absolute()
            .top_0()
            .left_0()
            .size_full();
        Some(if strong {
            layer
                .child(ring(STRONG_OUTLINE + STRONG_LINE, STRONG_LINE, 0xffffffff))
                .child(ring(STRONG_OUTLINE, STRONG_OUTLINE, t.colors.accent_line))
                .child(ring(0., STRONG_LINE, 0x000000ff))
        } else {
            layer.child(ring(OUTLINE_GAP + OUTLINE, OUTLINE, t.colors.accent_line))
        })
    }

    /// A key cap of the caption (`.kc`).
    fn caption_cap(t: &Theme, strong: bool, text: &str) -> Div {
        let colors = &t.colors;
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .min_w(px(22.))
            .h(px(22.))
            .px(px(6.))
            .mr(px(2.))
            .rounded(px(5.))
            .border_1()
            .border_b_2()
            .border_color(c(if strong { colors.ink } else { colors.ctrl_line }))
            .bg(c(colors.ctrl))
            .text_size(px(11.5))
            .font_weight(FontWeight(600.))
            .text_color(c(colors.ink))
            .child(text.to_owned())
    }

    /// The caption of the shelf navigation (`.where`): the place of the book in front and
    /// the keys, at the bottom in the middle. It is the live region of the view: a screen
    /// reader speaks each change of its words (role status, polite). The caption shows while
    /// the user moves with the keys, and goes when the user moves with the mouse or walks.
    /// It does not show while the search, a card, a read at a table, or the return from the
    /// reader shows. Without it, the live region is an element of 1 × 1 px with nothing to
    /// see.
    pub(super) fn render_caption(&self, t: &Theme, strong: bool) -> Div {
        let colors = &t.colors;
        let live = A11y::new(Role::Status)
            .label(self.screen.spoken_label())
            .live(Live::Polite);
        let shown = self.screen.keyboard
            && !self.screen.search_open
            && self.card().is_none()
            && self.reading.is_none()
            && self.returning.is_none();
        let line = self
            .screen
            .cursor
            .zip(self.library.as_ref())
            .filter(|_| shown)
            .map(|(slot, library)| {
                state::place_line(&library.layout.location(slot), library.book(slot))
            });
        let Some(line) = line else {
            return div()
                .debug_selector(|| "library3d-said".into())
                .a11y(live)
                .absolute()
                .top_0()
                .left_0()
                .size(px(1.));
        };
        let muted = if strong { colors.ink } else { colors.ink_2 };
        let place = div()
            .a11y_hidden()
            .flex()
            .items_baseline()
            .text_size(px(14.5))
            .line_height(px(21.))
            .whitespace_nowrap()
            .child(div().text_color(c(muted)).child(line.place))
            .child(div().mx(px(8.)).text_color(c(colors.ink_2)).child("—"))
            .child(
                div()
                    // Not UI text: a font family.
                    .font_family("Literata")
                    .font_weight(FontWeight(500.))
                    .child(line.title),
            )
            .children(line.by.map(|by| div().child(by)));
        let mut keys = div()
            .a11y_hidden()
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(px(12.))
            .line_height(px(22.))
            .text_color(c(muted));
        for (i, (caps, what)) in state::walk_keys().iter().enumerate() {
            if i > 0 {
                keys = keys.child(div().text_color(c(colors.ctrl_line)).child("·"));
            }
            keys = keys.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .children(caps.iter().map(|k| Self::caption_cap(t, strong, k)))
                    .child(*what),
            );
        }
        let panel = div()
            .debug_selector(|| "library3d-caption".into())
            .a11y(live)
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(9.))
            .px(px(18.))
            .py(px(12.))
            .rounded(px(14.))
            .bg(c(colors.panel))
            .shadow(shadows(t.shadow.pop))
            .when(strong, |d| d.border(px(1.5)).border_color(c(colors.ink)))
            .child(place)
            .child(keys);
        div()
            .absolute()
            .bottom(px(24.))
            .left_0()
            .w_full()
            .px(px(24.))
            .flex()
            .justify_center()
            .child(panel)
    }
}
