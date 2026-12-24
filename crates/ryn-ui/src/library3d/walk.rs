use gpui::{A11y, Live, Role};
use ryn_library3d::layout::{Edge, Move, Moved, Step, pan};

use super::cues::Cue;
use super::*;

const OUTLINE_GAP: f32 = 2.;
const OUTLINE: f32 = 3.;
const STRONG_OUTLINE: f32 = 4.;
const STRONG_LINE: f32 = 2.;

impl Library3dView {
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
                    self.stop_moving();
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

    pub fn is_moving(&self) -> bool {
        self.moving.is_some()
    }

    fn ready_to_walk(&mut self, cx: &mut Context<Self>) -> bool {
        if self.library.is_none() || self.reading.is_some() || self.returning.is_some() {
            return false;
        }
        self.arrival = None;
        if self.screen.panel_slot.is_some() {
            self.put_back_and_lock(false, cx);
            self.focus_next = true;
        }
        true
    }

    fn arrive(&mut self, from: Option<usize>, moved: Moved, cx: &mut Context<Self>) {
        let (Some(library), Some(pose)) = (self.library.as_ref(), self.pose()) else {
            return;
        };
        let layout = &library.layout;
        let location = layout.location(moved.slot);
        let note = moved.edge.and_then(|e| state::edge_note(e, &location));
        let words = state::spoken_place(&location, library.book(moved.slot), note);
        let there = self
            .moving
            .as_ref()
            .is_none_or(|m| !state::camera_moved(&m.end(), &layout.view_of_book(moved.slot)));
        let step = (from != Some(moved.slot) || !there)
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
            None => {
                if let Some(m) = &mut self.moving {
                    m.then = None;
                }
            }
        }
        self.pointer.unlock();
        self.keys = Input::default();
        self.screen.walk_to(moved.slot);
        self.screen.say(words);
        cx.notify();
    }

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
        if let Some(m) = &mut self.moving {
            m.then = Some(slot);
            cx.notify();
            return;
        }
        self.take_out(slot, cx);
    }

    pub(super) fn greet(&mut self) {
        if self.greeted || !self.shown() {
            return;
        }
        self.greeted = true;
        if let Some(tier) = self.screen.tier {
            let words = if self.card().is_some() {
                state::entered_with_card(tier, self.screen.count)
            } else {
                state::entered(tier, self.screen.count)
            };
            self.screen.say(words);
        }
    }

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

    /// The live region of the view. Without the caption it stays as an element of 1 × 1 px, so a
    /// screen reader still speaks the words.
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
