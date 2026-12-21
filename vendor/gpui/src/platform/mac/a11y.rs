//! Readwyn: the AccessKit adapter of a window on macOS (READWYN.md, "The change: a tree
//! for screen readers").
//!
//! The view of the window answers the accessibility questions of the system with the
//! adapter: its children, the element with the focus, and the element at a point. The
//! first question activates the tree: the window collects it from the next frame on.

use std::{cell::RefCell, ffi::c_void, rc::Rc};

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, TreeUpdate};
use cocoa::{base::id, foundation::NSPoint};
use objc::runtime::{Object, Sel};

use crate::a11y::A11yLink;

struct Activation {
    link: A11yLink,
    wake: Rc<dyn Fn()>,
}

impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        // The window sends the whole tree with its next frame.
        self.link.activate();
        (self.wake)();
        None
    }
}

struct Actions {
    link: A11yLink,
    wake: Rc<dyn Fn()>,
}

impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        self.link.request(request);
        (self.wake)();
    }
}

pub(crate) struct MacA11y {
    adapter: accesskit_macos::Adapter,
    activation: Activation,
}

pub(crate) type MacA11yRef = Rc<RefCell<MacA11y>>;

/// The adapter of the view `view`.
///
/// # Safety
///
/// `view` must be a valid view, and the call must run on the main thread.
pub(crate) unsafe fn install(view: *mut c_void, link: A11yLink, wake: Rc<dyn Fn()>) -> MacA11yRef {
    let actions = Actions {
        link: link.clone(),
        wake: wake.clone(),
    };
    // SAFETY: the caller gives a valid view on the main thread.
    let adapter = unsafe { accesskit_macos::Adapter::new(view, false, actions) };
    Rc::new(RefCell::new(MacA11y {
        adapter,
        activation: Activation { link, wake },
    }))
}

pub(crate) fn update(a11y: &MacA11yRef, update: TreeUpdate) {
    let events = match a11y.try_borrow_mut() {
        Ok(mut a11y) => a11y.adapter.update_if_active(|| update),
        Err(_) => None,
    };
    if let Some(events) = events {
        events.raise();
    }
}

pub(crate) fn window_focus(a11y: &MacA11yRef, focused: bool) {
    let events = match a11y.try_borrow_mut() {
        Ok(mut a11y) => a11y.adapter.update_view_focus_state(focused),
        Err(_) => None,
    };
    if let Some(events) = events {
        events.raise();
    }
}

pub(crate) fn children(a11y: &MacA11yRef) -> id {
    match a11y.try_borrow_mut() {
        Ok(mut a11y) => {
            let a11y = &mut *a11y;
            a11y.adapter.view_children(&mut a11y.activation) as id
        }
        Err(_) => std::ptr::null_mut(),
    }
}

pub(crate) fn focused(a11y: &MacA11yRef) -> id {
    match a11y.try_borrow_mut() {
        Ok(mut a11y) => {
            let a11y = &mut *a11y;
            a11y.adapter.focus(&mut a11y.activation) as id
        }
        Err(_) => std::ptr::null_mut(),
    }
}

pub(crate) fn hit_test(a11y: &MacA11yRef, point: NSPoint) -> id {
    match a11y.try_borrow_mut() {
        Ok(mut a11y) => {
            let a11y = &mut *a11y;
            let point = accesskit_macos::NSPoint::new(point.x, point.y);
            a11y.adapter.hit_test(point, &mut a11y.activation) as id
        }
        Err(_) => std::ptr::null_mut(),
    }
}

/// The selectors of the view, for `ClassDecl::add_method`.
pub(crate) type ChildrenFn = extern "C" fn(&Object, Sel) -> id;
pub(crate) type HitTestFn = extern "C" fn(&Object, Sel, NSPoint) -> id;

/// Readwyn: the selectors of the search of the rotor of VoiceOver, on the view and on the
/// window (`vendor/accesskit_macos/READWYN.md`, "The search of the rotor").
pub(crate) type NamesFn = extern "C" fn(&Object, Sel) -> id;
pub(crate) type ParameterizedFn = extern "C" fn(&Object, Sel, id, id) -> id;

/// The parameterized attributes `inherited` of a class, and the two of the search.
pub(crate) fn parameterized_names(inherited: id) -> id {
    // SAFETY: AppKit gives null or an array of strings.
    unsafe { accesskit_macos::Adapter::view_parameterized_attribute_names(inherited.cast()) as id }
}

/// True if the parameterized attribute `attr` is one of the search.
pub(crate) fn is_search(attr: id) -> bool {
    // SAFETY: AppKit gives null or a string.
    unsafe { accesskit_macos::Adapter::is_search_attribute(attr.cast()) }
}

/// The answer to the search `attr` with the dictionary `parameter`, over the whole tree.
pub(crate) fn search(a11y: &MacA11yRef, attr: id, parameter: id) -> id {
    match a11y.try_borrow_mut() {
        Ok(mut a11y) => {
            let a11y = &mut *a11y;
            // SAFETY: AppKit gives a string and null or an object.
            unsafe {
                a11y.adapter
                    .view_search(attr.cast(), parameter.cast(), &mut a11y.activation)
                    as id
            }
        }
        Err(_) => std::ptr::null_mut(),
    }
}

/// Writes a parameterized attribute that a client asked the view or the window for to the
/// log of the questions (`RYN_AX_LOG`, debug builds).
pub(crate) fn log_parameterized(who: &str, attr: id, parameter: id) {
    // SAFETY: AppKit gives a string and null or an object.
    unsafe { accesskit_macos::Adapter::log_parameterized(who, attr.cast(), parameter.cast()) }
}
