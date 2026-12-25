use std::time::Duration;

use futures::channel::oneshot;
use gpui::{App, AsyncApp, Global, Task};

/// Longer than two checks of the server: a request to show a page can come just after the
/// activation.
const ACTIVE_FOR: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Presence {
    hidden: bool,
    waiters: Vec<oneshot::Sender<()>>,
    active: Option<Task<()>>,
}

impl Global for Presence {}

impl Presence {
    pub fn is_shown(&self) -> bool {
        !self.hidden
    }

    pub fn set_shown(&mut self, shown: bool) {
        self.hidden = !shown;
        if shown {
            for waiter in self.waiters.drain(..) {
                let _ = waiter.send(());
            }
        }
    }

    pub fn wait(&mut self) -> Option<oneshot::Receiver<()>> {
        if !self.hidden {
            return None;
        }
        let (waiter, wait) = oneshot::channel();
        self.waiters.push(waiter);
        Some(wait)
    }
}

pub fn set_shown(shown: bool, cx: &mut App) {
    let presence = cx.default_global::<Presence>();
    presence.active = None;
    presence.set_shown(shown);
}

/// macOS activates an app whose windows are all minimized and shows none of them: the app counts as
/// shown for a while, so that it reads why it was activated.
pub fn activated(cx: &mut App) {
    let presence = cx.default_global::<Presence>();
    if presence.is_shown() && presence.active.is_none() {
        return;
    }
    presence.set_shown(true);
    let end = cx.spawn(async move |cx| {
        cx.background_executor().timer(ACTIVE_FOR).await;
        let _ = cx.update(|cx| cx.default_global::<Presence>().set_shown(false));
    });
    cx.default_global::<Presence>().active = Some(end);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Occlusion { visible: bool },
    Active,
    Request,
}

pub fn changed(change: Change, cx: &mut App) {
    match change {
        Change::Occlusion { visible } => set_shown(visible, cx),
        Change::Active | Change::Request => activated(cx),
    }
}

pub async fn shown(cx: &mut AsyncApp) {
    let wait = cx
        .update(|cx| cx.default_global::<Presence>().wait())
        .ok()
        .flatten();
    if let Some(wait) = wait {
        let _ = wait.await;
    }
}

/// The server calls it after a request to show a page: macOS sends no activation to an app that is
/// active already.
pub fn wake_app() {
    #[cfg(target_os = "macos")]
    mac::wake_app();
}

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
    use objc::runtime::{Object, YES};
    use objc::{class, msg_send, sel, sel_impl};

    use super::Change;

    type Id = *mut Object;
    type Observer = (Id, Id, fn() -> Change);

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSApplicationDidChangeOcclusionStateNotification: Id;
        static NSApplicationDidBecomeActiveNotification: Id;
    }

    const VISIBLE: usize = 1 << 1;

    fn visible() -> bool {
        // SAFETY: NSApplication calls on the main thread, with the shared application.
        unsafe {
            let app: Id = msg_send![class!(NSApplication), sharedApplication];
            let state: usize = msg_send![app, occlusionState];
            state & VISIBLE != 0
        }
    }

    fn wake_name() -> Id {
        // SAFETY: NSString copies the C string.
        unsafe {
            msg_send![class!(NSString), stringWithUTF8String: c"com.readwyn.Readwyn.wake".as_ptr()]
        }
    }

    fn between_apps() -> Id {
        // SAFETY: the class is a part of Foundation.
        unsafe { msg_send![class!(NSDistributedNotificationCenter), defaultCenter] }
    }

    pub fn wake_app() {
        let nil: Id = std::ptr::null_mut();
        // SAFETY: Foundation calls with valid objects.
        unsafe {
            let _: () = msg_send![between_apps(),
                postNotificationName: wake_name()
                object: nil
                userInfo: nil
                deliverImmediately: YES];
        }
    }

    pub fn watch(cx: &mut App) {
        let (changes, mut states) = futures::channel::mpsc::unbounded::<Change>();
        // SAFETY: the class is a part of Foundation, and AppKit sets both names before `main`.
        let (center, occlusion, active): (Id, Id, Id) = unsafe {
            (
                msg_send![class!(NSNotificationCenter), defaultCenter],
                NSApplicationDidChangeOcclusionStateNotification,
                NSApplicationDidBecomeActiveNotification,
            )
        };
        let observers: [Observer; 3] = [
            (center, occlusion, || Change::Occlusion {
                visible: visible(),
            }),
            (center, active, || Change::Active),
            (between_apps(), wake_name(), || Change::Request),
        ];
        for (center, name, change) in observers {
            let changes = changes.clone();
            // SAFETY: the notification center copies the block and keeps the observer for the
            // life of the process. Both centers post on the main thread.
            unsafe {
                let block = ConcreteBlock::new(move |_note: Id| {
                    let _ = changes.unbounded_send(change());
                })
                .copy();
                let nil: Id = std::ptr::null_mut();
                let _: Id = msg_send![center,
                    addObserverForName: name
                    object: nil
                    queue: nil
                    usingBlock: &*block];
            }
        }
        cx.spawn(async move |cx| {
            while let Some(change) = states.next().await {
                if cx.update(|cx| super::changed(change, cx)).is_err() {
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
