//! Readwyn: the AccessKit adapter of a window on Linux, for AT-SPI (READWYN.md, "The
//! change: a tree for screen readers").
//!
//! The adapter runs its own D-Bus connection on a thread of AccessKit. It activates the
//! tree when the accessibility bus is on, for example while Orca runs. The window looks
//! at the link at each frame request: the Linux backends request frames at the refresh
//! rate, so they need no waker.

use accesskit::{
    ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Rect, TreeUpdate,
};

use crate::a11y::A11yLink;

struct Activation(A11yLink);

impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.activate();
        None
    }
}

struct Actions(A11yLink);

impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        self.0.request(request);
    }
}

struct Deactivation(A11yLink);

impl DeactivationHandler for Deactivation {
    fn deactivate_accessibility(&mut self) {
        self.0.deactivate();
    }
}

/// The calls of the window to its adapter. A test stands in for AccessKit with it.
trait Adapter {
    /// Gives the update to the tree if the screen reader asked for the tree. Returns true
    /// if the adapter took the update.
    fn update(&mut self, update: TreeUpdate) -> bool;
    /// Tells the adapter whether the window has the focus of the system.
    fn focus(&mut self, focused: bool);
    /// Tells the adapter where the window is on the screen, in physical pixels.
    fn place(&mut self, place: Rect);
}

impl Adapter for accesskit_unix::Adapter {
    fn update(&mut self, update: TreeUpdate) -> bool {
        let mut taken = false;
        self.update_if_active(|| {
            taken = true;
            update
        });
        taken
    }

    fn focus(&mut self, focused: bool) {
        self.update_window_focus_state(focused);
    }

    fn place(&mut self, place: Rect) {
        self.set_root_window_bounds(place, place);
    }
}

/// The focus of the system, as the adapter gets it.
///
/// AccessKit sends `window:activate` only when the focus of the window changes while the
/// tree is active. A window that has the focus before the screen reader asks for its tree
/// (the first window of the app, while Orca already runs) never sent it. The AT-SPI
/// device of Orca on X11 sets its key grabs on the focused window again only at such an
/// event, at a FocusIn of the root window, or at the Orca key: the grabs stayed on the
/// window that had the focus before the app, and the keys of Orca (`KP_Enter`) also
/// reached the app. So the first tree goes to the adapter without the focus, and the focus
/// comes after it: the adapter then sends `window:activate`.
#[derive(Default)]
struct WindowFocus {
    focused: bool,
    tree_sent: bool,
}

impl WindowFocus {
    fn update(&mut self, adapter: &mut impl Adapter, update: TreeUpdate) {
        if self.tree_sent {
            adapter.update(update);
            return;
        }
        adapter.focus(false);
        self.tree_sent = adapter.update(update);
        adapter.focus(self.focused);
    }

    fn set(&mut self, adapter: &mut impl Adapter, focused: bool) {
        self.focused = focused;
        adapter.focus(focused);
    }
}

/// The adapter of one window, after `install`.
pub(crate) struct LinuxA11y<A = accesskit_unix::Adapter> {
    adapter: Option<A>,
    focus: WindowFocus,
    place: Option<Rect>,
}

impl<A> Default for LinuxA11y<A> {
    fn default() -> Self {
        LinuxA11y {
            adapter: None,
            focus: WindowFocus::default(),
            place: None,
        }
    }
}

impl LinuxA11y {
    pub(crate) fn install(&mut self, link: A11yLink) {
        self.start(accesskit_unix::Adapter::new(
            Activation(link.clone()),
            Actions(link.clone()),
            Deactivation(link),
        ));
    }
}

#[allow(private_bounds)]
impl<A: Adapter> LinuxA11y<A> {
    fn start(&mut self, mut adapter: A) {
        if let Some(place) = self.place {
            adapter.place(place);
        }
        self.adapter = Some(adapter);
    }

    pub(crate) fn update(&mut self, update: TreeUpdate) {
        if let Some(adapter) = self.adapter.as_mut() {
            self.focus.update(adapter, update);
        }
    }

    pub(crate) fn window_focus(&mut self, focused: bool) {
        match self.adapter.as_mut() {
            Some(adapter) => self.focus.set(adapter, focused),
            None => self.focus.focused = focused,
        }
    }

    /// The window on the screen, in physical pixels. The tree has its origin at the origin of the
    /// window, so a tool that clicks on a node, or that asks which node is under the pointer,
    /// needs this place. Only X11 tells it.
    pub(crate) fn window_place(&mut self, place: Rect) {
        self.place = Some(place);
        if let Some(adapter) = self.adapter.as_mut() {
            adapter.place(place);
        }
    }
}

#[cfg(test)]
mod tests {
    use accesskit::{Node, NodeId, Role, TreeId, TreeInfo};

    use super::*;

    /// AccessKit of Linux, as the window sees it: the screen reader asks for the tree, the
    /// first update makes the tree, and a change of the focus of an active tree sends
    /// `window:activate` or `window:deactivate`.
    #[derive(Default)]
    struct Fake {
        asked: bool,
        tree: bool,
        focused: bool,
        events: Vec<&'static str>,
        places: Vec<Rect>,
    }

    impl Adapter for Fake {
        fn place(&mut self, place: Rect) {
            self.places.push(place);
        }

        fn update(&mut self, _update: TreeUpdate) -> bool {
            if self.asked {
                self.tree = true;
            }
            self.asked
        }

        fn focus(&mut self, focused: bool) {
            if self.tree && focused != self.focused {
                self.events.push(if focused {
                    "window:activate"
                } else {
                    "window:deactivate"
                });
            }
            self.focused = focused;
        }
    }

    fn tree() -> TreeUpdate {
        let root = NodeId(0);
        TreeUpdate {
            nodes: vec![(root, Node::new(Role::Window))],
            tree: Some(TreeInfo::new(root)),
            tree_id: TreeId::ROOT,
            focus: root,
        }
    }

    /// The first window of the app has the focus before Orca asks for its tree. Orca's
    /// AT-SPI device sets its key grabs on the window only at `window:activate`: without
    /// it, `KP_Enter` (where am I) also pressed the focused button.
    #[test]
    fn a_window_with_the_focus_says_that_it_is_active_with_its_first_tree() {
        let mut fake = Fake::default();
        let mut focus = WindowFocus::default();
        focus.set(&mut fake, true);
        fake.asked = true;
        focus.update(&mut fake, tree());
        assert_eq!(fake.events, ["window:activate"]);
        assert!(fake.focused);
        focus.update(&mut fake, tree());
        assert_eq!(
            fake.events,
            ["window:activate"],
            "a later update says nothing"
        );
    }

    #[test]
    fn a_window_without_the_focus_says_nothing_with_its_first_tree() {
        let mut fake = Fake::default();
        let mut focus = WindowFocus::default();
        fake.asked = true;
        focus.update(&mut fake, tree());
        assert!(fake.events.is_empty());
        focus.set(&mut fake, true);
        assert_eq!(fake.events, ["window:activate"]);
    }

    /// An update before the screen reader asks makes no tree: the adapter keeps the focus,
    /// and the first tree says it.
    #[test]
    fn an_update_before_the_screen_reader_asks_keeps_the_focus() {
        let mut fake = Fake::default();
        let mut focus = WindowFocus::default();
        focus.set(&mut fake, true);
        focus.update(&mut fake, tree());
        assert!(fake.focused);
        assert!(fake.events.is_empty());
        fake.asked = true;
        focus.update(&mut fake, tree());
        assert_eq!(fake.events, ["window:activate"]);
    }

    /// Without the place, a click of an assistive tool on a control landed as far from it as the
    /// window is from the corner of the screen.
    #[test]
    fn the_adapter_knows_the_place_of_the_window_from_its_start() {
        let mut window = LinuxA11y::<Fake>::default();
        let first = Rect::new(31., 47., 1247., 767.);
        window.window_place(first);
        window.start(Fake::default());
        let moved = Rect::new(100., 60., 1316., 780.);
        window.window_place(moved);
        assert_eq!(window.adapter.unwrap().places, [first, moved]);
    }
}
