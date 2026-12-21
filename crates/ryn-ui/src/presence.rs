//! Whether the app shows on the screen (`docs/engine/performance-targets.md`, "A hidden
//! app"). The timers of the library window wait while it does not: the check for devices,
//! the check of the server, and the watch of the jobs. When the app shows again, each
//! timer that waits runs at once, then at its interval.
//!
//! The app is hidden while no part of a window of Readwyn is visible on the screen: the
//! app is hidden (⌘H), each window is minimized, or other windows cover them all. macOS
//! gives this as the occlusion state of the app (`NSApplication.occlusionState`). Linux
//! and Windows give no such state to GPUI: there the app always counts as shown.

use futures::channel::oneshot;
use gpui::{App, AsyncApp, Global};

/// The state of the app and the timers that wait for it to show.
#[derive(Default)]
pub struct Presence {
    hidden: bool,
    waiters: Vec<oneshot::Sender<()>>,
}

impl Global for Presence {}

impl Presence {
    pub fn is_shown(&self) -> bool {
        !self.hidden
    }

    /// Takes the state of the app. When the app shows again, each timer that waits runs.
    pub fn set_shown(&mut self, shown: bool) {
        self.hidden = !shown;
        if shown {
            for waiter in self.waiters.drain(..) {
                let _ = waiter.send(());
            }
        }
    }

    /// `None` while the app shows: the timer runs now. Else the wait until the app shows.
    pub fn wait(&mut self) -> Option<oneshot::Receiver<()>> {
        if !self.hidden {
            return None;
        }
        let (waiter, wait) = oneshot::channel();
        self.waiters.push(waiter);
        Some(wait)
    }
}

/// Sets whether the app shows. macOS calls it at each change ([`watch`]); the layout tests
/// call it to hide the app.
pub fn set_shown(shown: bool, cx: &mut App) {
    cx.default_global::<Presence>().set_shown(shown);
}

/// Waits until the app shows: at once while it shows. A timer of the library window
/// awaits it before each run.
pub async fn shown(cx: &mut AsyncApp) {
    let wait = cx
        .update(|cx| cx.default_global::<Presence>().wait())
        .ok()
        .flatten();
    if let Some(wait) = wait {
        let _ = wait.await;
    }
}

/// Starts to follow the state of the app: on macOS, the notification of each change of
/// its occlusion state. Linux and Windows have nothing to follow.
pub fn watch(cx: &mut App) {
    #[cfg(target_os = "macos")]
    mac::watch(cx);
    #[cfg(not(target_os = "macos"))]
    let _ = cx;
}

#[cfg(target_os = "macos")]
mod mac {
    use block::ConcreteBlock;
    use futures::StreamExt;
    use gpui::App;
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    type Id = *mut Object;

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSApplicationDidChangeOcclusionStateNotification: Id;
    }

    /// `NSApplicationOcclusionStateVisible`: a part of a window of the app is visible.
    const VISIBLE: usize = 1 << 1;

    /// True if a part of a window of the app is visible on the screen.
    fn visible() -> bool {
        // SAFETY: NSApplication calls on the main thread, with the shared application.
        unsafe {
            let app: Id = msg_send![class!(NSApplication), sharedApplication];
            let state: usize = msg_send![app, occlusionState];
            state & VISIBLE != 0
        }
    }

    pub fn watch(cx: &mut App) {
        let (changes, mut states) = futures::channel::mpsc::unbounded::<()>();
        // SAFETY: the notification center copies the block and keeps the observer for the
        // life of the process. AppKit posts the notification on the main thread.
        unsafe {
            let center: Id = msg_send![class!(NSNotificationCenter), defaultCenter];
            let block = ConcreteBlock::new(move |_note: Id| {
                let _ = changes.unbounded_send(());
            })
            .copy();
            let nil: Id = std::ptr::null_mut();
            let _: Id = msg_send![center,
                addObserverForName: NSApplicationDidChangeOcclusionStateNotification
                object: nil
                queue: nil
                usingBlock: &*block];
        }
        cx.spawn(async move |cx| {
            while states.next().await.is_some() {
                let shown = visible();
                if cx.update(|cx| super::set_shown(shown, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }
}

#[cfg(test)]
#[path = "presence_tests.rs"]
mod tests;
