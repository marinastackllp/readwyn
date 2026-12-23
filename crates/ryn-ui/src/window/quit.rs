//! The alert of a quit while an import from calibre runs in the app
//! (`QuitWhileImporting.dc.html`): Quit (⌘Q), the close of the library window, and a quit
//! by the system ask first, and only "Stop and Quit" ends the app. "Keep importing" and
//! Escape close the alert. The state is in `ryn_view::import::quit`. The alert shows over
//! each view of the window: the screens, a book, a comic, the 3D library, and the story.
//!
//! The same quits ask "Discard N changes?" first while "Edit details" (of one book or of
//! many books) has changes that the library does not have, as Escape and "Cancel" of the
//! sheet do. The app does not quit after the answer: the user quits again. A step of the
//! user that shows another library asks in the same way (`LibraryWindow::asks_before_switch`),
//! and so does a change of the server in Settings (`crate::switch_may_go_on`).
//!
//! A restart of the app (`crate::restart`) asks the same questions, and "Stop and Quit"
//! then starts the app again.
//!
//! The end of the window or of the app also stores what the user did not store yet
//! (`LibraryWindow::store_at_end`).

use ryn_text::text;
use ryn_view::import::{QuitStep, quit};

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
    /// note editor of the reader, the reviews that wait for their save, the text of the note
    /// editors of the highlights, and the changes of the held toasts. No call can wait for its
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
        self.store_reviews_at_end(cx);
        self.store_typed_notes_at_end(cx);
        self.run_held_now();
    }

    /// Quit (⌘Q, the menu): the app quits, or the alert shows first.
    pub fn request_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quit_step(false, window, cx) == QuitStep::Now {
            cx.quit();
        }
    }

    /// The close of the library window: the app quits with it (`crate::run`), so the close
    /// asks as Quit does.
    pub fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.quit_step(false, window, cx) == QuitStep::Now {
            window.remove_window();
        }
    }

    /// Whether a close of the window or a quit by the system (the close button and the Dock
    /// of macOS, the window manager of Linux, the sign-out of Windows) may go on now. False
    /// shows the alert in its place.
    pub fn close_may_go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.quit_step(false, window, cx) == QuitStep::Now
    }

    /// Whether a restart of the app may go on now. False shows the alert in its place.
    pub(crate) fn restart_may_go_on(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.quit_step(true, window, cx) == QuitStep::Now
    }

    /// The step of a quit, or of a `restart`, with the alert in focus if it shows. The jobs
    /// of now decide: a logout can come while the app is hidden, and then the jobs of the
    /// window are old (`crate::presence`).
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

    /// True if a quit loses changes of the sheet of one book or of many books. A typed name
    /// goes into its list before, as at "Cancel". A sheet whose save runs counts too: the
    /// save can fail, and then only the sheet has the changes.
    fn unsaved_details(&mut self, cx: &mut Context<Self>) -> bool {
        self.add_typed_names(cx);
        self.add_typed_many_names(cx);
        self.unsaved_edit(cx)
            || self
                .many_form()
                .is_some_and(|form| form.needs_discard_confirm())
    }

    /// Whether a step of the user that shows another library must wait, because the switch
    /// closes a sheet with changes that the library does not have
    /// (`Self::close_library_sheets`). True asks "Discard N changes?" at the end of this
    /// update: a reply of a call has no window. The user takes the step again after the
    /// answer.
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

    /// Whether a change of the server in Settings may go on now: the libraries of another
    /// server close the same sheets. False shows "Discard N changes?" in its place.
    pub(crate) fn switch_may_go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let asks = self.unsaved_details(cx);
        if asks {
            self.ask_discard(window, cx);
        }
        !asks
    }

    /// Shows "Discard N changes?" of the sheet with the changes, with the focus. A book file
    /// from the desktop and the 3D library can cover the sheet: they close first. While the
    /// save of the sheet runs, no alert shows, as at "Cancel": the toast says "Saving…".
    fn ask_discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.cancel_quit();
        self.close_open_reader(cx);
        if self.state.screen == Screen::Library3d {
            self.leave_library_3d(cx);
        }
        // The window takes the close of the reader after this call, and gives the focus to
        // the page below: the alert takes the focus after that.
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
            // A book and a comic give the alert no text style.
            .type_style(&t.text.body)
            .into_any_element(),
        )
    }

    /// "Stop and Quit": the import stops as "Stop import" does, and the app quits, or starts
    /// again, when it has ended (`ryn_view::import::quit::stop_import_for_quit`). The app also
    /// quits if the stop fails: the import then did not end, as before the alert.
    fn confirm_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = self.state.confirm_quit() else {
            return;
        };
        window.focus(&self.focus.main);
        let busy = text!("window-quit-stopping-import");
        self.call_result(
            Some(busy),
            cx,
            move |backend| quit::stop_import_for_quit(backend, job, &std::thread::sleep),
            |this, _, cx| {
                if this.state.quit.restart {
                    // The system can refuse the restart, and then the app goes on: a later
                    // quit must not wait for this stop.
                    this.state.quit.stopping = false;
                    cx.restart();
                } else {
                    cx.quit();
                }
            },
        );
    }

    /// "Keep importing", Escape: the alert closes, and the app does not quit. The trap of the
    /// alert gives the focus back to the control that had it (`InteractiveElement::tab_trap`).
    fn cancel_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.cancel_quit();
        window.focus(&self.focus.main);
        cx.notify();
    }
}
