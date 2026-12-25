use ryn_text::text;
use ryn_view::import::{QuitStep, quit};

use crate::window::prelude::*;

pub(crate) fn close_window(window: &mut Window, cx: &mut App) {
    match window.root::<LibraryWindow>().flatten() {
        Some(view) => view.update(cx, |view, cx| view.request_close(window, cx)),
        None => window.remove_window(),
    }
}

pub(crate) fn close_front(window: &mut Window, cx: &mut App) {
    match window.root::<LibraryWindow>().flatten() {
        Some(view) => view.update(cx, |view, cx| view.close_front(window, cx)),
        None => window.remove_window(),
    }
}

impl LibraryWindow {
    /// No call can wait for its reply at the end: each store runs at once.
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
            reader.update(cx, |reader, cx| reader.end_note_at_end(cx));
        }
        let unsaved = crate::shared::unsaved_notes(cx);
        let waiting = unsaved.stop_at_end(self.backend.as_ref());
        self.store_reviews_at_end(cx);
        self.store_field_changes_at_end();
        self.store_typed_notes_at_end(cx);
        // Last: a note of the reader joins a note of the book page, which replaces the stored one.
        unsaved.store_at_end(self.backend.as_ref(), &waiting);
        self.run_held_now();
    }

    pub fn request_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quit_step(false, window, cx) == QuitStep::Now {
            cx.quit();
        }
    }

    pub fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quit_step(false, window, cx) == QuitStep::Now {
            window.remove_window();
        }
    }

    pub fn close_may_go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.quit_step(false, window, cx) == QuitStep::Now
    }

    pub(crate) fn restart_may_go_on(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.quit_step(true, window, cx) == QuitStep::Now
    }

    /// The jobs of now decide: a logout can come while the app is hidden, and then the jobs of the
    /// window are old.
    fn quit_step(
        &mut self,
        restart: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> QuitStep {
        // Before the question of the import: its "Stop and Quit" ends the app.
        if self.unsaved_details(cx) {
            self.ask_discard(window, cx);
            return QuitStep::Ask;
        }
        if self.state.quit_needs_jobs()
            && let Some(found) =
                background::wait_for(&self.backend, cx, quit::JOBS_WAIT, quit::jobs_for_quit)
        {
            self.jobs_found(found, false, cx);
        }
        let step = if restart {
            self.state.ask_restart()
        } else {
            self.state.ask_quit()
        };
        if step == QuitStep::Ask {
            window.focus(&self.focus.quit_alert);
            if let Some(view) = &self.library3d {
                view.update(cx, |view, cx| view.release_input(cx));
            }
            cx.notify();
        }
        step
    }

    /// A sheet whose save runs counts too: the save can fail, and then only the sheet has the
    /// changes.
    fn unsaved_details(&mut self, cx: &mut Context<Self>) -> bool {
        self.add_typed_names(cx);
        self.add_typed_many_names(cx);
        self.unsaved_edit(cx)
            || self
                .many_form()
                .is_some_and(|form| form.needs_discard_confirm())
    }

    pub(crate) fn asks_before_switch(&mut self, cx: &mut Context<Self>) -> bool {
        let asks = self.unsaved_details(cx);
        if asks {
            cx.defer(|cx| {
                if let Some(window) = crate::library_window(cx) {
                    let _ = window.update(cx, |view, window, cx| view.ask_discard(window, cx));
                }
            });
        }
        asks
    }

    pub(crate) fn switch_may_go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let asks = self.unsaved_details(cx);
        if asks {
            self.ask_discard(window, cx);
        }
        !asks
    }

    fn ask_discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.cancel_quit();
        self.close_open_reader(cx);
        if self.state.screen == Screen::Library3d {
            self.leave_library_3d(cx);
        }
        // The window takes the close of the reader after this call, and gives the focus to the page
        // below: the alert takes the focus after that.
        cx.defer_in(window, |this, window, cx| {
            this.focus.focus_window = false;
            this.book.focus_action = false;
            // "Cancel" of many books closes only the menu while a menu is open.
            this.desk.menu = None;
            if this.unsaved_edit(cx) {
                this.cancel_edit(window, cx);
            } else {
                this.cancel_many(window, cx);
            }
        });
    }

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
            // A book and a comic give the alert no text style.
            .type_style(&t.text.body)
            .into_any_element(),
        )
    }

    /// The app also quits if a stop fails.
    fn confirm_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.state.confirm_quit() {
            return;
        }
        window.focus(&self.focus.main);
        let busy = text!("window-quit-stopping-import");
        self.call_result(
            Some(busy),
            cx,
            move |backend| quit::stop_imports_for_quit(backend, &std::thread::sleep),
            |this, _, cx| {
                if this.state.quit.restart {
                    // The system can refuse the restart, and then the app goes on: a later quit
                    // must not wait for this stop.
                    this.state.quit.stopping = false;
                    crate::start_again(cx);
                } else {
                    cx.quit();
                }
            },
        );
    }

    fn cancel_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.cancel_quit();
        window.focus(&self.focus.main);
        cx.notify();
    }
}
