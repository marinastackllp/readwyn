//! Readwyn: the accessibility tree and the zoom of a window (READWYN.md, "The change: a
//! tree for screen readers" and "The change: zoom").

use super::{FocusId, Window};
use crate::a11y::{A11yFrame, A11yReach, A11yTextRun, ROOT_ID};
use crate::{
    App, Bounds, HitboxBehavior, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, ScrollDelta,
    ScrollWheelEvent, TouchPhase, point,
};
use accesskit::{Action, ActionData, ActionRequest, Node, NodeId};

/// Readwyn: an open tab trap (`Window::settle_traps`).
pub(super) struct OpenTrap {
    key: u64,
    /// The focus before the trap opened, to give it back.
    back: Option<FocusId>,
    /// The tab stop in the trap that had the focus last.
    inside: Option<FocusId>,
}

/// Readwyn: the key of the key context of an element that asks for the repeats of a held Return:
/// `return` (Shift-Return too) or `shift_return`.
pub const RETURN_REPEATS: &str = "return_repeats";

/// The place of a control that went away, between its tab stops that remain.
pub(super) struct FocusPlace {
    /// The element that has the focus of the control.
    at: FocusId,
    pub(super) before: Option<FocusId>,
    pub(super) after: Option<FocusId>,
}

impl super::Frame {
    /// Readwyn: the control that `trap` gives its first focus to: a focus handle of the app or
    /// a text field, then an element that asks for the first focus (the chosen item of a
    /// menu), else the first tab stop.
    fn first_focus_in(&self, trap: &crate::tab_stop::TabTrap) -> Option<crate::FocusHandle> {
        let auto = &self.auto_focus_ids;
        let stops = &self.tab_stops;
        match stops.first_preferring(trap, |handle| !auto.contains(&handle.id)) {
            Some(first) if auto.contains(&first.id) => {
                stops.first_preferring(trap, |handle| self.first_focus_ids.contains(&handle.id))
            }
            other => other,
        }
    }
}

impl Window {
    /// True while the paint collects the accessibility tree: an assistive technology uses
    /// it, or a test asked for it. A custom element adds its nodes only then.
    pub fn a11y_collecting(&self) -> bool {
        self.next_frame.a11y.collecting
    }

    /// Collect the accessibility tree at every frame, also without an assistive
    /// technology. For tests.
    pub fn set_a11y_forced(&mut self, forced: bool) {
        self.a11y_forced = forced;
        self.refresh();
    }

    /// The nodes of the accessibility tree of the last frame, root first. Empty if no
    /// frame collected the tree.
    pub fn a11y_nodes(&self) -> Vec<(NodeId, Node)> {
        self.a11y_sent.nodes()
    }

    /// The nodes that the last frame gave anew, and the nodes of the parts that it gave
    /// again from the cache (`Self::a11y_cached`). For tests: the work of a frame.
    pub fn a11y_frame_counts(&self) -> (usize, usize) {
        self.a11y_counts
    }

    /// The node of the element that has the focus, in the last collected tree.
    pub fn a11y_focus(&self) -> Option<NodeId> {
        self.a11y_sent.focus()
    }

    /// Readwyn: the node that holds a closed menu of a dialog in the tree of the adapter,
    /// and the nodes of that menu, while they stay there after the focus left them
    /// (`A11ySent::update_at`). [`Self::a11y_nodes`] gives the frame without them. For
    /// tests.
    pub fn a11y_lingering(&self) -> Option<(NodeId, Vec<NodeId>)> {
        self.a11y_sent.lingering()
    }

    /// The nodes that the focus of the tree went to, frame by frame, since the last call,
    /// while the tree is forced (`Self::set_a11y_forced`). For tests: a screen reader names
    /// each of them, also a focus that stays for one frame only.
    pub fn a11y_take_focus_moves(&mut self) -> Vec<NodeId> {
        std::mem::take(&mut self.a11y_focus_moves)
    }

    /// Start a node of a custom element: the nodes and the text that the element paints
    /// until [`Self::a11y_end`] are its children.
    pub fn a11y_begin(&mut self, a11y: &crate::A11y, bounds: Bounds<Pixels>) {
        let pushed = self.next_frame.a11y.push(Some(a11y), None, bounds, None);
        self.a11y_open.push(pushed);
    }

    /// Start a node of a custom element that the focus handle `focus` names: while the
    /// handle has the focus, the screen reader is on this node (the page of the reader).
    pub fn a11y_begin_focused(
        &mut self,
        a11y: &crate::A11y,
        bounds: Bounds<Pixels>,
        focus: &crate::FocusHandle,
    ) {
        let pushed = self
            .next_frame
            .a11y
            .push(Some(a11y), None, bounds, Some(focus));
        self.a11y_open.push(pushed);
    }

    /// Start a node of a custom element whose coordinate space is moved by `by`: its
    /// `bounds` and the bounds of the nodes in it are relative to `by` (a translation of
    /// AccessKit). A part of the tree that only moves, for example a page of a chapter
    /// that a page turn moves, then stays the same (`Self::a11y_cached`).
    pub fn a11y_begin_moved(
        &mut self,
        a11y: &crate::A11y,
        bounds: Bounds<Pixels>,
        by: Point<Pixels>,
    ) {
        let pushed = self
            .next_frame
            .a11y
            .push_moved(Some(a11y), None, bounds, None, Some(by));
        self.a11y_open.push(pushed);
    }

    /// Gives the nodes that `give` adds to the tree, or the same nodes as an earlier frame
    /// without a call of `give`, if that frame gave them under `key` with the same `stamp`.
    /// The update of the adapter then compares none of them. The nodes must have stable
    /// ids (`A11y::key`, `A11yTextRun::key`), no focus handle, and no node that the
    /// element needs to act on (a click of the screen reader). A part that a frame does
    /// not give leaves the cache. `stamp` must change when anything that `give` adds
    /// changes.
    pub fn a11y_cached(&mut self, key: u64, stamp: u64, give: impl FnOnce(&mut Window)) {
        if !self.a11y_collecting() {
            return;
        }
        if self.next_frame.a11y.give_kept(&self.a11y_cache, key, stamp) {
            return;
        }
        let Some(mark) = self.next_frame.a11y.mark() else {
            return;
        };
        let open = self.a11y_open.len();
        give(self);
        // A node that `give` left open closes here.
        while self.a11y_open.len() > open {
            self.a11y_end();
        }
        self.next_frame.a11y.built(mark, key, stamp);
    }

    /// What the open node of a custom element (a document) does when a screen reader
    /// reaches one of the runs with a key in it (`A11yReach`): it asks to scroll the run
    /// into view, or puts the caret or the selection of the document in it.
    pub fn a11y_on_reach(
        &mut self,
        handler: impl Fn(&crate::A11yReach, &mut Window, &mut App) + 'static,
    ) {
        self.next_frame.a11y.on_reach(std::rc::Rc::new(handler));
    }

    /// Puts the caret of the open document (of a custom element) at `character` of the run
    /// with the key `key` (`A11yTextRun::key`), in place of the start of its first run. The
    /// run can be in a part that the frame keeps (`Self::a11y_cached`). A selected run of
    /// the document wins.
    pub fn a11y_caret_at(&mut self, key: u64, character: usize) {
        self.next_frame.a11y.caret_at(key, character);
    }

    /// Gives the open document the run with the key `key` as the place where Orca reads on
    /// (`flow_to`), while its caret stays elsewhere. A selected run of the document wins.
    pub fn a11y_reads_on_from(&mut self, key: u64) {
        self.next_frame.a11y.reads_on_from(key);
    }

    /// Names the node with the key `key` of the open document as the place for the cursor of
    /// VoiceOver (`details`), also while text is selected.
    pub fn a11y_cursor_goes_to(&mut self, key: u64) {
        self.next_frame.a11y.cursor_goes_to(key);
    }

    /// Does what an assistive technology asks, as if its adapter asked it. Public for tests.
    pub fn a11y_perform(&mut self, request: ActionRequest, cx: &mut App) {
        self.in_user_act(|window| window.a11y_act(request, cx));
    }

    /// Readwyn: the paint of a `Deferred` element reached its place: the deferred draw
    /// `index` of the frame goes into the dialog that holds this place in the tree, if any
    /// (`A11yFrame::deferred_place`).
    pub(crate) fn a11y_defer_place(&mut self, index: usize) {
        let place = self.next_frame.a11y.deferred_place();
        if let Some(draw) = self.next_frame.deferred_draws.get_mut(index) {
            draw.a11y_place = place;
        }
    }

    /// End the node of [`Self::a11y_begin`].
    pub fn a11y_end(&mut self) {
        if let Some(pushed) = self.a11y_open.pop() {
            self.next_frame.a11y.pop(pushed);
        }
    }

    /// A line of a document that a custom element paints, for reading by line, word, and
    /// character. `bounds` is the box of the line in the window.
    pub fn a11y_text_run(&mut self, run: &A11yTextRun, bounds: Bounds<Pixels>) {
        self.next_frame.a11y.text_run(run, bounds);
    }

    /// Makes `focus` a tab stop at this place of the paint: a part of a custom element that
    /// the keyboard reaches, for example a link of a page. Call it in the paint, and
    /// call [`Self::set_focus_handle`] for the handle in the prepaint of the element, so
    /// that the keys go to the element while the handle has the focus.
    pub fn insert_tab_stop(&mut self, focus: &crate::FocusHandle) {
        self.next_frame
            .tab_stops
            .insert(&focus.clone().tab_stop(true));
    }

    /// Paints the focus ring around `bounds` with the corner `radius` of the part, as the
    /// window paints it for a focused tab stop: over everything else, at the end of the
    /// frame, outside `bounds` by the gap and the width of the ring. For a part of a
    /// custom element that has the focus (`Self::insert_tab_stop`). It paints nothing
    /// while the focus is not visible (`Self::focus_visible`).
    pub fn paint_focus_ring(&mut self, bounds: Bounds<Pixels>, radius: Pixels, cx: &App) {
        if !self.focus_visible() {
            return;
        }
        let Some(ring) = cx.try_global::<crate::FocusRing>().copied() else {
            return;
        };
        let grow = ring.offset + ring.width;
        let mut mask = self.content_mask();
        mask.bounds = mask.bounds.dilate(grow + crate::px(1.));
        self.next_frame.focus_rings.push(super::FocusRingRequest {
            bounds: bounds.dilate(grow),
            radii: crate::Corners::all(radius + grow),
            mask,
            ring,
        });
    }

    /// Readwyn: the custom element (not a `div`) that inserted `hitbox` takes a click, a
    /// mouse down, or a mouse up there itself, for example the resize edges of a window
    /// without a frame. A press of the screen reader treats it as a control: it does not
    /// click another control through it or on it (`Self::a11y_click_point`,
    /// `Self::a11y_blocked_middle`). A `div` with a mouse listener records its hitbox
    /// itself. Call it in the paint of the element.
    pub fn a11y_control_hitbox(&mut self, hitbox: &crate::Hitbox) {
        self.next_frame.a11y.set_custom_control(hitbox.id);
    }

    /// A text that a custom element paints.
    pub fn a11y_text(&mut self, text: &str, bounds: Bounds<Pixels>) {
        self.next_frame.a11y.text(text, bounds);
    }

    pub(super) fn send_a11y_tree(&mut self, now: std::time::Instant) {
        let full = self.a11y_shared.take_wants_full();
        let frame: &mut A11yFrame = &mut self.next_frame.a11y;
        let focus = frame.node_of_focus(self.focus);
        let (nodes, kept) = frame.take_nodes(&mut self.a11y_cache);
        self.a11y_counts = (nodes.len(), self.a11y_cache.count(&kept));
        if nodes.is_empty() {
            return;
        }
        // The adapter knows whether the window has the focus of the system: a screen
        // reader names the focused element only then.
        let active = self.active.get();
        if self.a11y_window_active != Some(active) {
            self.a11y_window_active = Some(active);
            self.platform_window.a11y_window_focus(active);
        }
        let shared_active = self.a11y_shared.is_active();
        if self.a11y_forced && self.a11y_sent.focus() != Some(focus) {
            self.a11y_focus_moves.push(focus);
        }
        if let Some(update) =
            self.a11y_sent
                .update_at(nodes, &kept, &self.a11y_cache, focus, full, now)
        {
            if shared_active {
                self.platform_window.a11y_update(update);
            }
        }
    }

    /// The requests of an assistive technology: the whole tree, or an action.
    pub(super) fn a11y_service(&mut self, cx: &mut App) {
        if self.a11y_shared.is_active() && self.a11y_shared.wants_full() {
            self.refresh();
        }
        for request in self.a11y_shared.take_requests() {
            self.a11y_perform(request, cx);
        }
    }

    fn a11y_act(&mut self, request: ActionRequest, cx: &mut App) {
        let id = request.target_node;
        let bounds = self.rendered_frame.a11y.bounds.get(&id).copied();
        let handle = self.rendered_frame.a11y.focus_handles.get(&id).cloned();
        match request.action {
            // A screen reader reached a run with a key: the element of its document shows
            // it (`Self::a11y_on_reach`).
            Action::ScrollIntoView => {
                let reach = self.rendered_frame.a11y.reach_of(id, &self.a11y_cache);
                if let Some((key, handler)) = reach {
                    let reach = A11yReach {
                        key,
                        character: 0,
                        caret: false,
                    };
                    handler(&reach, self, cx);
                }
            }
            Action::SetTextSelection => {
                let Some(ActionData::SetTextSelection(selection)) = request.data else {
                    return;
                };
                let at = selection.focus;
                let reach = self.rendered_frame.a11y.reach_of(at.node, &self.a11y_cache);
                if let Some((key, handler)) = reach {
                    let reach = A11yReach {
                        key,
                        character: at.character_index,
                        caret: true,
                    };
                    handler(&reach, self, cx);
                }
            }
            // Readwyn: the screen reader moved the focus, as Tab does: each scroll container
            // that holds the control scrolls it into sight, and its focus ring shows.
            // Otherwise a click of the screen reader on it goes past the window.
            Action::Focus => {
                if let Some(handle) = handle {
                    self.focus_visible = true;
                    self.reveal_focus = true;
                    self.focus(&handle);
                }
            }
            // Readwyn: a press of a control does what a click of the mouse on it does, in the
            // order of the presses (`Self::a11y_run_presses`).
            Action::Click => {
                if id == ROOT_ID {
                    return;
                }
                self.reveal_click.push_back(id);
                if !self.revealing_click {
                    self.a11y_run_presses(cx);
                }
            }
            Action::Increment | Action::Decrement => {
                if let Some(handle) = handle {
                    self.focus(&handle);
                }
                let grows_left = self.rendered_frame.a11y.grow_left.contains(&id);
                let key = if (request.action == Action::Increment) != grows_left {
                    "right"
                } else {
                    "left"
                };
                self.synthetic_key(key, cx);
            }
            Action::ScrollUp | Action::ScrollDown => {
                if let Some(bounds) = bounds {
                    let lines = if request.action == Action::ScrollUp {
                        3.
                    } else {
                        -3.
                    };
                    let position = self.zoomed(bounds.center());
                    self.dispatch_event(
                        PlatformInput::ScrollWheel(ScrollWheelEvent {
                            position,
                            delta: ScrollDelta::Lines(point(0., lines)),
                            modifiers: Modifiers::default(),
                            touch_phase: TouchPhase::Moved,
                        }),
                        cx,
                    );
                }
            }
            _ => {}
        }
    }

    /// Does the presses of the screen reader that wait (`reveal_click`), in order. A press
    /// clicks its node at [`Self::a11y_click_point`]. If the node has no such point and
    /// the mouse reaches a scroll container of it ([`Self::a11y_scroll_reached`]), each
    /// scroll container that holds it scrolls it into sight first, and its click and the
    /// presses after it come when a frame scrolls no more (`Window::draw`). Else the press
    /// clicks at [`Self::a11y_blocked_middle`], or does nothing. A later press never comes
    /// before an earlier one: the screen reader sent them in this order, and a press can
    /// depend on the one before it.
    pub(super) fn a11y_run_presses(&mut self, cx: &mut App) {
        while let Some(&id) = self.reveal_click.front() {
            if let Some(at) = self.a11y_click_point(id) {
                self.reveal_click.pop_front();
                self.synthetic_click(at, cx);
            } else if self.a11y_scroll_reached(id) {
                self.revealing_click = true;
                self.refresh();
                return;
            } else {
                self.reveal_click.pop_front();
                if let Some(at) = self.a11y_blocked_middle(id) {
                    self.synthetic_click(at, cx);
                }
            }
        }
    }

    /// The click of the node `id` of the last frame after its scroll into sight: at
    /// [`Self::a11y_click_point`], else at [`Self::a11y_blocked_middle`], else no click.
    pub(super) fn a11y_click(&mut self, id: NodeId, cx: &mut App) {
        if let Some(at) = self
            .a11y_click_point(id)
            .or_else(|| self.a11y_blocked_middle(id))
        {
            self.synthetic_click(at, cx);
        }
    }

    /// The point of the node `id` of the last frame where a press clicks it: the first
    /// point, from the middle to the edges, where the hit test reaches the hitbox of the
    /// node before the hitbox of any other control. If no point is such, the first point
    /// where it reaches the hitbox of the node before the hitbox of a control in the node:
    /// a control over the node that is not in it does not refuse the point, as it does not
    /// stop a click of the mouse there. A control of a custom element
    /// (`Self::a11y_control_hitbox`) is in the node if the node holds the element. A point
    /// on a control in the node (a button of a card), out of sight, or under an element
    /// that blocks the mouse (`InteractiveElement::occlude`) never counts. A node without a
    /// hitbox of its own has its middle.
    ///
    /// The point is in the space of the hitboxes, for the hit test and for the click: the
    /// bounds of the node add the move of a moved part of the tree
    /// (`Window::a11y_begin_moved`), and its hitbox does not.
    fn a11y_click_point(&self, id: NodeId) -> Option<Point<Pixels>> {
        let a11y = &self.rendered_frame.a11y;
        let bounds = *a11y.bounds.get(&id)?;
        let Some(node) = a11y.hitbox(id) else {
            return Some(bounds.center());
        };
        let bounds = Bounds::new(bounds.origin - node.offset, bounds.size);
        // A control over the node refuses a point: any control, or only a control in the
        // node (`in_node_only`).
        let refuses = |hitbox: crate::HitboxId, in_node_only: bool| {
            if let Some(other) = a11y.control_of(hitbox) {
                other != id && (!in_node_only || a11y.is_inside(other, id))
            } else if let Some(within) = a11y.custom_control(hitbox) {
                !in_node_only
                    || within.is_some_and(|other| other == id || a11y.is_inside(other, id))
            } else {
                false
            }
        };
        let reaches = |at: &Point<Pixels>, in_node_only: bool| {
            let hit = self.rendered_frame.hit_test(*at);
            for hitbox in hit.ids.iter().take(hit.hover_hitbox_count) {
                if *hitbox == node.hitbox {
                    return true;
                }
                if refuses(*hitbox, in_node_only) {
                    return false;
                }
            }
            false
        };
        sample_points(bounds)
            .find(|at| reaches(at, false))
            .or_else(|| sample_points(bounds).find(|at| reaches(at, true)))
    }

    /// The middle of the node `id` of the last frame, if the top element there is a layer
    /// that blocks the mouse and has no action of its own in the tree: a menu backdrop (no
    /// node) or the scrim of a sheet (a group). The middle must be in sight in the part of
    /// the node that its scroll containers and the window show, and the layer must be no
    /// control in the node. A click of the mouse on the node there clicks the layer, and
    /// the layer closes the menu or the sheet: a press of a node with no point
    /// (`Self::a11y_click_point`) does the same. A control on top at the middle (a menu
    /// item, a field of a sheet, a toast with an action) gets no click: its action is not
    /// the action of the node, and neither does a control of a custom element (the resize
    /// edge of a window without a frame, `Self::a11y_control_hitbox`). The point is in the
    /// space of the hitboxes.
    fn a11y_blocked_middle(&self, id: NodeId) -> Option<Point<Pixels>> {
        let frame = &self.rendered_frame;
        let node = frame.a11y.hitbox(id)?;
        let at = frame.a11y.bounds.get(&id)?.center() - node.offset;
        let hitbox_of = |id| frame.hitboxes.iter().find(|h| h.id == id);
        let own = hitbox_of(node.hitbox)?;
        if !own.bounds.intersect(&own.content_mask.bounds).contains(&at) {
            return None;
        }
        let top = *frame.hit_test(at).ids.first()?;
        let blocks = hitbox_of(top).is_some_and(|h| h.behavior != HitboxBehavior::Normal)
            && !frame.a11y.pressable(top)
            && frame.a11y.custom_control(top).is_none();
        let in_node = frame
            .a11y
            .control_of(top)
            .is_some_and(|other| other == id || frame.a11y.is_inside(other, id));
        (blocks && !in_node).then_some(at)
    }

    /// True if the mouse reaches a scroll container that holds the node `id` of the last
    /// frame, at a point of its part in sight: the press of a control out of sight may
    /// scroll it into sight. Behind a layer that blocks the mouse (the scrim of a sheet),
    /// the mouse can scroll nothing, and the press does nothing.
    fn a11y_scroll_reached(&self, id: NodeId) -> bool {
        let Some(node) = self.rendered_frame.a11y.hitbox(id) else {
            return false;
        };
        node.scrolls.iter().any(|scroll| {
            let Some(hitbox) = self
                .rendered_frame
                .hitboxes
                .iter()
                .find(|h| h.id == *scroll)
            else {
                return false;
            };
            let seen = hitbox.bounds.intersect(&hitbox.content_mask.bounds);
            !seen.is_empty()
                && sample_points(seen)
                    .any(|at| self.rendered_frame.hit_test(at).ids.contains(scroll))
        })
    }

    /// Readwyn: each scroll container that holds the focused element, or the control that a
    /// screen reader clicked, scrolls it into sight (`reveal_focus`, `reveal_click`).
    pub fn revealing(&self) -> bool {
        self.reveal_focus || self.revealing_click
    }

    fn synthetic_click(&mut self, at: Point<Pixels>, cx: &mut App) {
        let position = self.zoomed(at);
        let events = [
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                pressed_button: None,
                modifiers: Modifiers::default(),
            }),
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
        ];
        for event in events {
            self.dispatch_event(event, cx);
        }
    }

    fn synthetic_key(&mut self, key: &str, cx: &mut App) {
        let Ok(keystroke) = Keystroke::parse(key) else {
            return;
        };
        self.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
            }),
            cx,
        );
        self.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
    }

    /// True if the focused control shows its focus ring: the keyboard moved the focus, and
    /// no click came after (the CSS `:focus-visible`).
    pub fn focus_visible(&self) -> bool {
        self.focus_visible
    }

    /// Show or hide the focus ring of the focused control, for a focus that the app moves
    /// for the keyboard: the first field of a sheet that the keyboard opened.
    pub fn set_focus_visible(&mut self, visible: bool) {
        if self.focus_visible != visible {
            self.focus_visible = visible;
            self.refresh();
        }
    }

    /// The zoom of the content: 1.0, or more for larger text. The content is laid out in
    /// a viewport that is smaller by the zoom, and drawn larger by it.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Set the zoom of the content (READWYN.md, "The change: zoom").
    pub fn set_zoom(&mut self, zoom: f32, cx: &mut App) {
        let zoom = if zoom.is_finite() {
            zoom.clamp(0.5, 3.0)
        } else {
            1.0
        };
        if (zoom - self.zoom).abs() < f32::EPSILON {
            return;
        }
        let ratio = self.zoom / zoom;
        self.mouse_position = point(self.mouse_position.x * ratio, self.mouse_position.y * ratio);
        self.zoom = zoom;
        self.bounds_changed(cx);
        // A zoom set while the window draws takes effect in the next frame: lay it out
        // again then.
        self.on_next_frame(|window, _| window.refresh());
    }

    /// A point of the content in the coordinates of the platform window.
    pub(crate) fn zoomed(&self, at: Point<Pixels>) -> Point<Pixels> {
        point(at.x * self.zoom, at.y * self.zoom)
    }

    /// A point of the platform window in the coordinates of the content.
    pub(crate) fn unzoomed(&self, at: Point<Pixels>) -> Point<Pixels> {
        point(at.x / self.zoom, at.y / self.zoom)
    }

    /// The input of the platform in the coordinates of the content.
    pub(crate) fn unzoom_input(&self, event: PlatformInput) -> PlatformInput {
        if (self.zoom - 1.0).abs() < f32::EPSILON {
            return event;
        }
        let z = self.zoom;
        let at = |p: Point<Pixels>| point(p.x / z, p.y / z);
        match event {
            PlatformInput::MouseMove(mut e) => {
                e.position = at(e.position);
                PlatformInput::MouseMove(e)
            }
            PlatformInput::MouseDown(mut e) => {
                e.position = at(e.position);
                PlatformInput::MouseDown(e)
            }
            PlatformInput::MouseUp(mut e) => {
                e.position = at(e.position);
                PlatformInput::MouseUp(e)
            }
            PlatformInput::ScrollWheel(mut e) => {
                e.position = at(e.position);
                if let ScrollDelta::Pixels(delta) = e.delta {
                    e.delta = ScrollDelta::Pixels(at(delta));
                }
                PlatformInput::ScrollWheel(e)
            }
            PlatformInput::Pinch(mut e) => {
                e.position = at(e.position);
                PlatformInput::Pinch(e)
            }
            PlatformInput::FileDrop(drop) => PlatformInput::FileDrop(match drop {
                crate::FileDropEvent::Entered { position, paths } => {
                    crate::FileDropEvent::Entered {
                        position: at(position),
                        paths,
                    }
                }
                crate::FileDropEvent::Pending { position } => crate::FileDropEvent::Pending {
                    position: at(position),
                },
                crate::FileDropEvent::Submit { position } => crate::FileDropEvent::Submit {
                    position: at(position),
                },
                crate::FileDropEvent::Exited => crate::FileDropEvent::Exited,
            }),
            other => other,
        }
    }
}

impl Window {
    /// Readwyn: the home of the focus in this frame. At the end of the frame, while no tab
    /// trap is open, a focus that is nowhere or on one of `nowhere` (the root of a window, a
    /// field that this frame does not show) goes to `home`, if `home` is a tab stop of the
    /// frame: a sheet that closes without a control to give the focus back to, or a field
    /// that went away, leaves the focus on a control and not on the window alone. The app
    /// calls it as it renders each frame.
    pub fn set_focus_home(&mut self, home: &crate::FocusHandle, nowhere: &[&crate::FocusHandle]) {
        self.next_frame.focus_home = Some((
            home.clone(),
            nowhere.iter().map(|handle| handle.id).collect(),
        ));
    }

    /// Readwyn: asks for another frame from inside the draw. `Window::refresh` does nothing
    /// while the window draws, so a focus that `settle_traps` moves at the end of a frame
    /// showed only at the next input: its focus ring, and the focus of the screen reader.
    fn redraw_after_draw(&mut self) {
        self.invalidator.set_dirty(true);
    }

    /// Readwyn: the focus of the tab traps (`InteractiveElement::tab_trap`). A new trap
    /// takes the focus to a tab stop in it: a focus handle of the app or a text field, else
    /// an element that asks for the first focus (`InteractiveElement::first_focus`), else the
    /// first one. A trap that is gone gives the focus back to the element that had it before the
    /// trap. Outside the traps, a focus that fell to the window alone goes to the home of
    /// the frame (`Window::set_focus_home`).
    ///
    /// It reads the frame that the window just drew, before the tree of that frame goes to
    /// the screen reader: a menu that closed sent the focus to the window first ("Readwyn
    /// frame") and to the control that opened the menu only with the next frame.
    pub(super) fn settle_traps(&mut self) {
        let traps = self.next_frame.traps.clone();
        let mut restore = None;
        while let Some(open) = self.trap_stack.last() {
            if traps.iter().any(|trap| trap.key == open.key) {
                break;
            }
            restore = Some(open.back);
            self.trap_stack.pop();
        }
        // A focus that the app moved out of the trap to a tab stop as it closed it stays: the
        // focus goes back only if it went with the trap, or if no control has it.
        let kept = self
            .focus
            .is_some_and(|focus| self.next_frame.tab_stops.contains(&focus));
        if let Some(back) = restore.filter(|_| !kept) {
            match back {
                Some(id)
                    if self
                        .next_frame
                        .dispatch_tree
                        .focusable_node_id(id)
                        .is_some() =>
                {
                    self.focus = Some(id);
                    self.redraw_after_draw();
                }
                _ => {}
            }
        }
        self.leave_gone_control();
        // Outside the traps, a focus that is nowhere, or on a handle that the app names as
        // nowhere, goes to the home of the frame, if the home is a tab stop of it.
        if traps.is_empty()
            && let Some((home, nowhere)) = self.next_frame.focus_home.as_ref()
            && self.focus != Some(home.id)
            && self.next_frame.tab_stops.contains(&home.id)
            && self.focus.is_none_or(|focus| nowhere.contains(&focus))
        {
            self.focus = Some(home.id);
            self.redraw_after_draw();
        }
        let Some(top) = traps.last() else {
            self.focus_outside_traps = self.focus;
            return;
        };
        let stops = &self.next_frame.tab_stops;
        let inside = self.focus.filter(|focus| stops.contains_in(top, focus));
        if let Some(open) = self.trap_stack.last_mut()
            && open.key == top.key
        {
            open.inside = inside.or(open.inside);
            return;
        }
        // The app can move the focus into a sheet as it opens it, before its first frame:
        // the first trap gives the focus back to where it was before any trap.
        let back = if self.trap_stack.is_empty() {
            self.focus_outside_traps
        } else {
            self.focus
        };
        self.trap_stack.push(OpenTrap {
            key: top.key,
            back,
            inside,
        });
        // A focus that the app put in the trap stays, but not one on a control over the trap (a
        // toast): Return would press it, not the button of the alert.
        if inside.is_some() {
            return;
        }
        if let Some(first) = self.next_frame.first_focus_in(top) {
            self.focus = Some(first.id);
            self.redraw_after_draw();
        }
    }

    /// Readwyn: prepaints an item of a list that draws only the items in sight
    /// (`Frame::focus_in_list`).
    pub(crate) fn prepaint_list_item(&mut self, prepaint: impl FnOnce(&mut Window)) {
        let before = self.next_frame.focus;
        prepaint(self);
        if self.next_frame.focus != before {
            self.next_frame.focus_in_list = true;
        }
    }

    /// Readwyn: a focus on a control that the last frame drew and this frame does not goes to
    /// the element of the open trap, else to the nearest element around the control that
    /// remains. It never goes to another control: the next key would press that one. A focus on
    /// an element that no frame drew yet stays: the app gives it before the element shows. A
    /// focus that the app holds on an item of a list stays too: the item can be out of sight
    /// only.
    fn leave_gone_control(&mut self) {
        let next = &self.next_frame;
        let last = &self.rendered_frame;
        let drawn = |id: &FocusId| next.dispatch_tree.focusable_node_id(*id).is_some();
        let Some(gone) = self.focus.filter(|id| !drawn(id)) else {
            return;
        };
        let path = last.dispatch_tree.focus_path(gone);
        let around = path.iter().rev().copied().find(|id| drawn(id));
        if last.focus_in_list && !last.auto_focus_ids.contains(&gone) {
            if let Some(around) = around {
                self.out_of_sight = Some((gone, around));
            }
            return;
        }
        if path.is_empty() {
            return;
        }
        // A trap that opens in this frame takes its first focus itself.
        let open = self
            .trap_stack
            .last()
            .filter(|open| next.traps.last().is_some_and(|trap| trap.key == open.key));
        let trap = open.and_then(|_| next.traps.last()?.focus.as_ref());
        let Some(at) = trap.map(|focus| focus.id).or(around) else {
            return;
        };
        let was_inside = |open: &OpenTrap| {
            let trap = last.traps.iter().find(|trap| trap.key == open.key);
            trap.is_some_and(|trap| last.tab_stops.contains_in(trap, &gone))
        };
        let (before, after) = match open {
            Some(open) if !was_inside(open) => (open.inside, open.inside),
            _ => last
                .tab_stops
                .beside(gone, |id| next.tab_stops.contains(id)),
        };
        self.focus = Some(at);
        self.focus_place = Some(FocusPlace { at, before, after });
        self.redraw_after_draw();
    }

    /// Readwyn: the tab stop that `beside` names, if the focus is still where a control that
    /// went away left it.
    pub(super) fn stop_beside_place(
        &self,
        beside: impl Fn(&FocusPlace) -> Option<FocusId>,
    ) -> Option<crate::FocusHandle> {
        let place = self.focus_place.as_ref()?;
        if self.focus != Some(place.at) {
            return None;
        }
        self.rendered_frame.tab_stops.stop(beside(place)?)
    }

    /// Readwyn: true for a repeat of a held Return or Space that the person did not ask for: the
    /// press moved the focus or went to another window, or no element asks for the repeats of Return.
    pub(super) fn repeat_does_nothing(&mut self, event: &crate::KeyDownEvent) -> bool {
        let key = &event.keystroke.key;
        if !matches!(key.as_str(), "enter" | "space") {
            return false;
        }
        if event.is_held {
            let press = self.held_press.as_ref();
            let stays = press.is_some_and(|(of, focus)| of == key && *focus == self.focus);
            return !stays || (key == "enter" && !self.return_repeats(event.keystroke.modifiers));
        }
        self.held_press = Some((key.clone(), self.focus));
        false
    }

    /// Readwyn: true if the element with the focus asks for the repeats of a Return with `modifiers`.
    fn return_repeats(&self, modifiers: crate::Modifiers) -> bool {
        let contexts = self.context_stack();
        let by = contexts.last().and_then(|context| context.get(RETURN_REPEATS));
        match by.map(|by| by.as_ref()) {
            Some("return") => !modifiers.modified() || modifiers == crate::Modifiers::shift(),
            Some("shift_return") => modifiers == crate::Modifiers::shift(),
            _ => false,
        }
    }

    /// Readwyn: true while an alert, a sheet, or a menu keeps Tab in it
    /// (`InteractiveElement::tab_trap`).
    pub fn trap_open(&self) -> bool {
        !self.trap_stack.is_empty()
    }

    /// Readwyn: gives a focus outside the open tab trap to the element of the trap, not to a
    /// control in it: the next Return would press that one. Tab then goes to the tab stop of the
    /// trap that had the focus last. The app calls it before a focused control over the trap (a
    /// button of a toast) goes. False if no trap is open, or if the element of the trap has no
    /// id.
    pub fn focus_open_trap(&mut self) -> bool {
        let Some(open) = self.trap_stack.last() else {
            return false;
        };
        let frame = &self.rendered_frame;
        let Some(trap) = frame.traps.iter().rfind(|trap| trap.key == open.key) else {
            return false;
        };
        let Some(handle) = trap.focus.clone() else {
            return false;
        };
        let stays = self
            .focus
            .is_some_and(|focus| frame.tab_stops.contains_in(trap, &focus));
        if !stays {
            let (at, inside) = (handle.id, open.inside);
            self.focus(&handle);
            self.focus_place = Some(FocusPlace {
                at,
                before: inside,
                after: inside,
            });
        }
        true
    }
}

impl Window {
    /// Readwyn: the least size of the content of the window, in the units of the platform
    /// (READWYN.md, "The change: zoom"). A window that is smaller grows to it.
    pub fn set_min_size(&mut self, min: crate::Size<Pixels>) {
        self.platform_window.set_min_size(min);
        let now = self.platform_window.content_size();
        if now.width < min.width || now.height < min.height {
            self.platform_window.resize(crate::size(
                now.width.max(min.width),
                now.height.max(min.height),
            ));
        }
    }
}

/// Readwyn: the points of `bounds` that a press of the screen reader tries, in order: the
/// middle first, then points nearer the edges.
fn sample_points(bounds: Bounds<Pixels>) -> impl Iterator<Item = Point<Pixels>> {
    /// The fractions of the width and the height that give the points, in order.
    const PLACES: [f32; 5] = [0.5, 0.25, 0.75, 0.1, 0.9];
    PLACES
        .iter()
        .flat_map(|y| PLACES.iter().map(move |x| (*x, *y)))
        .map(move |(x, y)| bounds.origin + point(bounds.size.width * x, bounds.size.height * y))
}
