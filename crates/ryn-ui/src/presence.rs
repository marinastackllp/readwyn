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

pub async fn shown(cx: &mut AsyncApp) {
    let wait = cx
        .update(|cx| cx.default_global::<Presence>().wait())
        .ok()
        .flatten();
    if let Some(wait) = wait {
        let _ = wait.await;
    }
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
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    type Id = *mut Object;

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSApplicationDidChangeOcclusionStateNotification: Id;
        static NSApplicationDidBecomeActiveNotification: Id;
    }

    const VISIBLE: usize = 1 << 1;

    #[derive(Clone, Copy)]
    enum Change {
        Occlusion,
        Active,
    }

    fn visible() -> bool {
        // SAFETY: NSApplication calls on the main thread, with the shared application.
        unsafe {
            let app: Id = msg_send![class!(NSApplication), sharedApplication];
            let state: usize = msg_send![app, occlusionState];
            state & VISIBLE != 0
        }
    }

    pub fn watch(cx: &mut App) {
        let (changes, mut states) = futures::channel::mpsc::unbounded::<Change>();
        // SAFETY: AppKit sets both names before `main`.
        let names = unsafe {
            [
                (
                    NSApplicationDidChangeOcclusionStateNotification,
                    Change::Occlusion,
                ),
                (NSApplicationDidBecomeActiveNotification, Change::Active),
            ]
        };
        for (name, change) in names {
            let changes = changes.clone();
            // SAFETY: the notification center copies the block and keeps the observer for the
            // life of the process. AppKit posts the notification on the main thread.
            unsafe {
                let center: Id = msg_send![class!(NSNotificationCenter), defaultCenter];
                let block = ConcreteBlock::new(move |_note: Id| {
                    let _ = changes.unbounded_send(change);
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
                let done = match change {
                    Change::Occlusion => {
                        let shown = visible();
                        cx.update(|cx| super::set_shown(shown, cx))
                    }
                    Change::Active => cx.update(super::activated),
                };
                if done.is_err() {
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
