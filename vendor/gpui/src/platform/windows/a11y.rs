//! Readwyn: the AccessKit adapter of a window on Windows, for UI Automation (READWYN.md,
//! "The change: a tree for screen readers").
//!
//! The window answers `WM_GETOBJECT` with the adapter. The first question for the client
//! area activates the tree: the window collects it from the next frame on. The adapter of
//! Windows never deactivates.
//!
//! UI Automation calls the providers of the nodes on threads of its own, not on the main
//! thread. So an action of a screen reader goes into the link, and the waker of the link
//! (`A11yShared::set_waker`, `src/window.rs`) wakes a task of the main thread, which does
//! the action and draws one frame.
//!
//! `accesskit_windows` uses the `windows` crate 0.62, and GPUI uses 0.61. The handles and
//! the message parameters go from one version to the other through their raw values.

use std::cell::RefCell;

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, TreeUpdate};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};

use crate::a11y::A11yLink;

struct Activation(A11yLink);

impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        // The window sends the whole tree with its next frame. `activate` runs the waker
        // of the link; it borrows nothing of the window, because this call runs inside
        // `WM_GETOBJECT`.
        self.0.activate();
        None
    }
}

/// The action handler runs on a thread of UI Automation.
struct Actions(A11yLink);

impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        self.0.request(request);
    }
}

struct Installed {
    adapter: accesskit_windows::Adapter,
    activation: Activation,
}

/// The adapter of one window, after `install`. The window keeps it in a cell of its own,
/// not in the state that the callbacks borrow: UI Automation can send `WM_GETOBJECT`
/// while the window runs a callback, for example while the adapter raises its events.
#[derive(Default)]
pub(crate) struct WindowsA11y {
    installed: Option<Installed>,
}

/// Makes the adapter of the window `hwnd`. The call must not run inside `WM_GETOBJECT`:
/// `accesskit_windows::Adapter::new` starts UI Automation.
pub(crate) fn install(a11y: &RefCell<WindowsA11y>, hwnd: HWND, link: A11yLink) {
    let hwnd = accesskit_windows::HWND(hwnd.0);
    let adapter = accesskit_windows::Adapter::new(hwnd, false, Actions(link.clone()));
    if let Ok(mut a11y) = a11y.try_borrow_mut() {
        a11y.installed = Some(Installed {
            adapter,
            activation: Activation(link),
        });
    }
}

/// Gives the adapter the changes of the tree. The adapter raises the events of the changes
/// after the borrow of the cell ends: UI Automation can send `WM_GETOBJECT` while it
/// raises them.
pub(crate) fn update(a11y: &RefCell<WindowsA11y>, update: TreeUpdate) {
    let events = match a11y.try_borrow_mut() {
        Ok(mut a11y) => a11y
            .installed
            .as_mut()
            .and_then(|installed| installed.adapter.update_if_active(|| update)),
        Err(_) => None,
    };
    if let Some(events) = events {
        events.raise();
    }
}

/// Tells the adapter whether the window has the focus of the system.
pub(crate) fn window_focus(a11y: &RefCell<WindowsA11y>, focused: bool) {
    let events = match a11y.try_borrow_mut() {
        Ok(mut a11y) => a11y
            .installed
            .as_mut()
            .and_then(|installed| installed.adapter.update_window_focus_state(focused)),
        Err(_) => None,
    };
    if let Some(events) = events {
        events.raise();
    }
}

/// The answer to `WM_GETOBJECT`, or `None` for the default handling (`DefWindowProcW`).
/// The adapter answers after the borrow of the cell ends: the answer can send a nested
/// `WM_GETOBJECT`.
pub(crate) fn get_object(
    a11y: &RefCell<WindowsA11y>,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<isize> {
    let mut cell = a11y.try_borrow_mut().ok()?;
    let installed = cell.installed.as_mut()?;
    let answer = installed.adapter.handle_wm_getobject(
        accesskit_windows::WPARAM(wparam.0),
        accesskit_windows::LPARAM(lparam.0),
        &mut installed.activation,
    );
    drop(cell);
    let answer: accesskit_windows::LRESULT = answer?.into();
    Some(answer.0)
}
