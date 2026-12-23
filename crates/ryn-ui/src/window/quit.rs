//! The alert of a quit while an import from calibre runs in the app
//! (`QuitWhileImporting.dc.html`): Quit (⌘Q) and the close of the library window ask
//! first, and only "Stop and Quit" ends the app. "Keep importing" and Escape close the
//! alert. The state is in `ryn_view::import::quit`.
//!
//! The end of the window or of the app also stores what the user did not store yet
//! (`LibraryWindow::store_at_end`).

use ryn_text::text;
use ryn_view::import::QuitStep;

use crate::window::prelude::*;

/// The close of a window by the close button of its title bar (`crate::chrome`) or by
/// File › Close: the library window asks first (`LibraryWindow::request_close`); another
/// window closes at once.
pub(crate) fn close_window(window: &mut Window, cx: &mut App) {
    match window.root::<LibraryWindow>().flatten() {
        Some(view) => view.update(cx, |view, cx| view.request_close(window, cx)),
        None => window.remove_window(),
    }
}

impl LibraryWindow {
    /// Stores what the window still holds when it closes or the app quits: the text of the
    /// note editor of the reader, and the changes of the held toasts. No call can wait for its
    /// reply then: each store runs at once.
    pub(super) fn store_at_end(&mut self, cx: &mut Context<Self>) {
        let release = cx.on_release(|this, cx| this.store_now(cx));
        let quit = cx.on_app_quit(|this, cx| {
            this.store_now(cx);
            async {}
        });
        self.watches._subscriptions.push(release);
        self.watches._subscriptions.push(quit);
    }

    fn store_now(&mut self, cx: &mut App) {
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, cx| reader.store_note_at_end(cx));
        }
        self.run_held_now();
    }

    /// Quit (⌘Q, the menu): the app quits, or the alert shows first.
    pub fn request_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quit_step(window, cx) == QuitStep::Now {
            cx.quit();
        }
    }

    /// The close of the library window: the app quits with it (`crate::run`), so the close
    /// asks as Quit does.
    pub fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quit_step(window, cx) == QuitStep::Now {
            window.remove_window();
        }
    }

    /// Whether a close of the window by the system (the close button of macOS, the window
    /// manager of Linux) may go on now. False shows the alert in its place.
    pub fn close_may_go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.quit_step(window, cx) == QuitStep::Now
    }

    /// The step of a quit, with the alert in focus if it shows.
    fn quit_step(&mut self, window: &mut Window, cx: &mut Context<Self>) -> QuitStep {
        let step = self.state.ask_quit();
        if step == QuitStep::Ask {
            window.focus(&self.focus.quit_alert);
            cx.notify();
        }
        step
    }

    /// The alert over the window: "Keep importing" (the default button) and "Stop and
    /// Quit".
    pub(crate) fn render_quit_alert(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (title, text) = self.state.quit_alert()?;
        let keep = sheet::alert_button(
            t,
            "quit-alert-keep",
            Kind::Primary,
            text!("window-quit-importing-keep"),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_quit(window, cx)));
        let quit = sheet::alert_button(
            t,
            "quit-alert-quit",
            Kind::Normal,
            text!("window-quit-importing-quit"),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.confirm_quit(window, cx)));
        Some(
            sheet::focused_alert(
                t,
                sheet::AlertText {
                    scrim: "quit-scrim",
                    id: "quit-alert",
                    title: &title,
                    text: &text,
                    buttons: vec![keep.into_any_element(), quit.into_any_element()],
                },
                &self.focus.quit_alert,
            )
            .on_action(
                cx.listener(|this, _: &CloseDialog, window, cx| this.cancel_quit(window, cx)),
            )
            .into_any_element(),
        )
    }

    /// "Stop and Quit": the import stops as "Stop import" does, and the app quits when it
    /// has ended (`ryn_view::import::quit::stop_import_for_quit`). The app also quits if the
    /// stop fails: the import then did not end, as before the alert.
    fn confirm_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = self.state.confirm_quit() else {
            return;
        };
        window.focus(&self.focus.main);
        let busy = text!("window-quit-stopping-import");
        self.call_result(
            Some(busy),
            cx,
            move |backend| {
                ryn_view::import::quit::stop_import_for_quit(backend, job, &std::thread::sleep)
            },
            |_, _, cx| cx.quit(),
        );
    }

    /// "Keep importing", Escape: the alert closes, and the app does not quit.
    fn cancel_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.cancel_quit();
        window.focus(&self.focus.main);
        cx.notify();
    }
}
