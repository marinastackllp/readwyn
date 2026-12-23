//! The window helpers that many screens share: the toast, the menu anchors, the toolbar and
//! page frames, and the focus and hover shortcuts.

use ryn_view::book::UndoDelete;

use crate::window::prelude::*;

/// The stable key of the status of the screen (`render_screen_status`), plus the number of
/// the screen: "screenst" in ASCII.
const SCREEN_STATUS_KEY: u64 = 0x7363_7265_656e_7374;
/// The key of the status of a connected e-reader, plus the number of the device: "device"
/// in ASCII. A new device is a new node, which a screen reader says.
const DEVICE_STATUS_KEY: u64 = 0x6465_7669_6365_0000;
/// The key of the status of the keys of the window, plus the count of F1: "keys" in ASCII.
/// Each F1 is a new node, which a screen reader says.
const KEYS_STATUS_KEY: u64 = 0x6b65_7973_0000_0000;
/// The key of the status of the libraries of another computer, plus its number: "remote"
/// in ASCII.
const REMOTE_STATUS_KEY: u64 = 0x7265_6d6f_7465_0000;
/// The key of the status of a request to pair, plus its number: "pair" in ASCII.
const PAIR_STATUS_KEY: u64 = 0x7061_6972_0000_0000;
/// The key of the status of a library that "Open" of Settings › Libraries showed, plus its
/// number: "opened" in ASCII.
const OPENED_STATUS_KEY: u64 = 0x6f70_656e_6564_0000;

/// The bounds of a button in the last frame, to place its menu
/// ([`LibraryWindow::anchor_below_or_over`]).
pub(crate) type Measured = std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>;

/// How long a message shows that goes by itself: the toast of the window and the toast of the
/// reader. It stays longer while the pointer or the focus is on it.
pub(crate) const MESSAGE_SHOWN_FOR: Duration = Duration::from_secs(5);

impl LibraryWindow {
    pub fn focus_search(&self, window: &mut Window, cx: &App) {
        window.focus(&self.inputs.search.focus_handle(cx));
    }

    pub fn focus_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.book.edit_review();
        window.focus(&self.inputs.review.focus_handle(cx));
        cx.notify();
    }

    /// The name of the screen of the sidebar that shows, for a screen reader: the focus stays on
    /// the item of the sidebar, so a live status says the new screen. The page of a book and of
    /// a series say their own title.
    ///
    /// The status has a stable id for each screen (`A11y::key`): a screen reader says a
    /// status that appears, and a status with the id of its place under the window would
    /// get a new id each time a sheet, a menu, or a toast before it came or went. Orca
    /// would then say "Library" again while the reader types in the search and when a sheet
    /// closes.
    pub(crate) fn render_screen_status(&self) -> Div {
        let name = match self.state.screen {
            Screen::Library | Screen::Library3d => {
                Some((1, ryn_text::text!("window-place-library")))
            }
            Screen::Notebook => Some((2, ryn_text::text!("window-place-notebook"))),
            Screen::Stats => Some((3, ryn_text::text!("window-place-stats"))),
            Screen::Health => Some((4, ryn_text::text!("window-place-health"))),
            Screen::Sync => Some((5, ryn_text::text!("window-place-sync"))),
            Screen::Book | Screen::Series => None,
        };
        let status = div().absolute().size_0();
        let status = match name {
            Some((screen, name)) => status.a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(name)
                    .live(gpui::Live::Polite)
                    .key(SCREEN_STATUS_KEY + screen),
            ),
            None => status,
        };
        let device = self.desk.device_said.as_ref().map(|(seq, words)| {
            div().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words.clone())
                    .live(gpui::Live::Polite)
                    .key(DEVICE_STATUS_KEY.wrapping_add(*seq)),
            )
        });
        let keys = (self.desk.keys_said > 0).then(|| {
            div().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(self.desk.keys_words.clone())
                    .live(gpui::Live::Polite)
                    .key(KEYS_STATUS_KEY.wrapping_add(self.desk.keys_said)),
            )
        });
        let remote = self.desk.remote_said.as_ref().map(|(seq, words)| {
            div().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words.clone())
                    .live(gpui::Live::Polite)
                    .key(REMOTE_STATUS_KEY.wrapping_add(*seq)),
            )
        });
        let request = self.desk.request_said.as_ref().map(|(seq, words)| {
            div().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words.clone())
                    .live(gpui::Live::Polite)
                    .key(PAIR_STATUS_KEY.wrapping_add(*seq)),
            )
        });
        let opened = self.desk.opened_said.as_ref().map(|(seq, _, words)| {
            div().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words.clone())
                    .live(gpui::Live::Polite)
                    .key(OPENED_STATUS_KEY.wrapping_add(*seq)),
            )
        });
        status
            .children(self.desk.announcement.map(|words| {
                div().a11y(
                    gpui::A11y::new(gpui::Role::Status)
                        .label(words)
                        .live(gpui::Live::Polite),
                )
            }))
            .children(device)
            .children(keys)
            .children(remote)
            .children(request)
            .children(opened)
    }

    /// F1 in the library window: a live status says the keys of the window, among them the
    /// key of Settings, so that the reader does not have to guess Ctrl+comma.
    /// The words are the keys of what shows: in the Filter dialog, on the page of a book,
    /// and in the Notebook, the keys of the library do nothing, so F1 does not name them
    /// there.
    pub(crate) fn say_window_keys(&mut self, cx: &mut Context<Self>) {
        self.desk.keys_said += 1;
        self.desk.keys_words = self.window_keys_spoken();
        cx.notify();
    }

    /// The keys of what shows, for a screen reader (`Self::say_window_keys`): the Filter
    /// dialog, the page of a book, the Notebook, the other places of the sidebar, else the
    /// library.
    fn window_keys_spoken(&self) -> String {
        let back = crate::keys::label("⇧Tab");
        let search = crate::keys::label("⌘F");
        let settings = crate::keys::label("⌘,");
        if self.desk.menu == Some(Menu::Filter) {
            return ryn_text::text!("window-keys-filter-spoken", back = back.as_str());
        }
        match self.state.screen {
            Screen::Book => ryn_text::text!("window-keys-book-spoken", back = back.as_str()),
            Screen::Notebook => ryn_text::text!("window-keys-notebook-spoken").to_owned(),
            Screen::Stats | Screen::Health | Screen::Sync => ryn_text::text!(
                "window-keys-place-spoken",
                back = back.as_str(),
                search = search.as_str(),
                settings = settings.as_str()
            ),
            Screen::Library | Screen::Library3d | Screen::Series => ryn_text::text!(
                "window-keys-spoken",
                back = back.as_str(),
                menu = crate::keys::label("⇧F10").as_str(),
                search = search.as_str(),
                add = crate::keys::label("⌘O").as_str(),
                settings = settings.as_str()
            ),
        }
    }

    /// The live status of a request to pair that comes while the library window shows the
    /// libraries of this computer: the name of the other device, the pairing number, and
    /// where Allow and Deny are. Without it, the request shows only in the card of the
    /// sidebar, and the reader learns of it only in Settings. Each request is said once.
    pub(crate) fn follow_pair_requests(&mut self) {
        let server = &self.state.server;
        let requests: &[ryn_api::PairRequest] = if server.shows_requests() {
            server.macs.requests.as_slice()
        } else {
            &[]
        };
        self.desk
            .requests_heard
            .retain(|id| requests.iter().any(|r| &r.id == id));
        let Some(request) = requests
            .iter()
            .rev()
            .find(|r| !self.desk.requests_heard.contains(&r.id))
        else {
            if requests.is_empty() {
                self.desk.request_said = None;
            }
            return;
        };
        let words = ryn_text::text!(
            "window-pair-request-spoken",
            name = request.name.as_str(),
            number = request.grouped_number(),
            back = crate::keys::label("⇧Tab").as_str()
        );
        self.desk
            .requests_heard
            .extend(requests.iter().map(|r| r.id.clone()));
        self.desk.status_seq += 1;
        self.desk.request_said = Some((self.desk.status_seq, words));
    }

    /// The live status of the library that "Open" of Settings › Libraries showed: "The
    /// window now shows Comics, No books yet." The window takes the focus before Orca
    /// handles the key, so Orca takes the new focus silently and says only "Readwyn frame".
    /// The status appears once the window is active, so that Orca says it in the window, and
    /// once the list of the books came, so that its line counts them. It goes when the
    /// window shows another library.
    pub(crate) fn follow_opened_library(&mut self, window: &Window) {
        if self
            .desk
            .opened_said
            .as_ref()
            .is_some_and(|(_, library, _)| self.state.library.current.as_ref() != Some(library))
        {
            self.desk.opened_said = None;
        }
        let Some((library, rows_version)) = self.desk.opened_pending.clone() else {
            return;
        };
        if self.state.library.current.as_ref() != Some(&library) {
            self.desk.opened_pending = None;
            return;
        }
        if !window.is_window_active() {
            return;
        }
        let Some(words) = self
            .state
            .library
            .opened_library_spoken(&library, rows_version)
        else {
            return;
        };
        self.desk.opened_pending = None;
        self.desk.status_seq += 1;
        self.desk.opened_said = Some((self.desk.status_seq, library, words));
    }

    /// The live status of the e-reader that is connected: its name and the line of the
    /// device card, "Kobo Libra Colour, Connected · 245 changes from the Kobo". It appears
    /// once for each device (`SyncState::device_seq`): as the app starts with a device
    /// connected, and as a device connects, once its changes are counted. The words stay as
    /// they were when it appeared, so a new count is not said again.
    pub(crate) fn follow_device_status(&mut self) {
        let sync = &self.state.sync;
        let Some(device) = sync.device() else {
            self.desk.device_said = None;
            return;
        };
        let seq = sync.device_seq();
        if self
            .desk
            .device_said
            .as_ref()
            .is_some_and(|(said, _)| *said == seq)
        {
            return;
        }
        let counts = sync.counts_of(&device.mount_point);
        if !device.needs_access && counts.is_none() {
            return;
        }
        let name = ryn_view::sync::device_name(device, sync.registered(), sync.known_of(device));
        let line = sync.card_spoken(device);
        // The status names the button of the card and where it is: otherwise the reader
        // hears the device and looks for it after the search. The button says "Open Sync"
        // when no direction has changes.
        let action = if device.needs_access {
            ryn_text::text!("window-device-access")
        } else {
            ryn_view::sync::device_card_button(counts)
        };
        let words = ryn_text::text!(
            "window-device-status-spoken",
            device = name.as_str(),
            line = line.as_str(),
            action = action,
            back = crate::keys::label("⇧Tab").as_str()
        );
        self.desk.device_said = Some((seq, words));
    }

    /// The title of the window: on another computer it names that computer, so the start of
    /// the app and each return to the window say it.
    pub(crate) fn follow_window_title(&mut self, window: &mut Window) {
        let connection = &self.state.server.connection;
        let title = if connection.shows_another_mac() {
            ryn_text::text!("window-title-remote", name = connection.name.as_str())
        } else {
            ryn_text::text!("window-title").to_owned()
        };
        if self.desk.window_title.as_deref() != Some(title.as_str()) {
            window.set_window_title(&title);
            self.desk.window_title = Some(title);
            // The title of another computer comes after the window first shows, and Orca
            // does not say the new name of the window: a live status says it.
            self.desk.remote_said = if connection.shows_another_mac() {
                self.desk.status_seq += 1;
                Some((
                    self.desk.status_seq,
                    ryn_text::text!(
                        "window-remote-status-spoken",
                        name = connection.name.as_str()
                    ),
                ))
            } else {
                None
            };
        }
    }

    /// Says that the file chooser of the system opens: on Linux the portal takes seconds to
    /// show it, and otherwise the reader hears nothing after "Add books".
    /// The status goes when the window is active again. A site calls it as it asks the
    /// system for files.
    pub fn say_chooser_opens(&mut self, cx: &mut Context<Self>) {
        self.desk.announcement = Some(ryn_text::text!("window-chooser-opens"));
        cx.notify();
    }

    /// The home of the focus in this frame (`Window::set_focus_home`): "Add books" of the
    /// welcome, else the search of the library. A sheet that closes without a control to
    /// give the focus back to, the end of the first run, and a field that went away leave
    /// the focus there, not on the window alone: there Orca says only "Readwyn frame", and
    /// the keys of the window do nothing. Other screens have no home: their focus stays where
    /// the app puts it.
    pub(crate) fn set_focus_home(&self, window: &mut Window, cx: &App) {
        let search = self.inputs.search.focus_handle(cx);
        if self.state.shows_welcome() {
            window.set_focus_home(&self.focus.welcome, &[&self.focus.main, &search]);
        } else if self.state.screen == Screen::Library {
            window.set_focus_home(&search, &[&self.focus.main, &self.focus.welcome]);
        }
    }

    pub(crate) fn info(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.state.notices.info(message);
        self.message_shown(cx);
        cx.notify();
    }

    /// Shows `message` as an error toast. It stays until the user dismisses it.
    pub(crate) fn error(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.state.notices.error(message);
        self.message_shown(cx);
        cx.notify();
    }

    /// Starts the toast of the message that the notices hold. An Undo of the toast before it
    /// ends or waits (`BookState::undo_toast_replaced`).
    pub(crate) fn message_shown(&mut self, cx: &mut Context<Self>) {
        self.desk.message_seq += 1;
        let is_error = self.state.notices.is_error;
        self.state.book.undo_toast_replaced(is_error);
        if is_error {
            self.watches._message_timer = Task::ready(());
            return;
        }
        self.hide_message_later(self.desk.message_seq, cx);
    }

    /// Hides the message `seq` after [`MESSAGE_SHOWN_FOR`], or later while the pointer or the focus
    /// is on the toast.
    fn hide_message_later(&mut self, seq: u64, cx: &mut Context<Self>) {
        self.watches._message_timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MESSAGE_SHOWN_FOR).await;
            let _ = this.update(cx, |view, cx| {
                if view.desk.message_seq == seq {
                    if view.desk.toast_hovered || view.desk.toast_focused.get() {
                        view.hide_message_later(seq, cx);
                    } else {
                        view.dismiss_message(cx);
                    }
                }
            });
        });
    }

    pub fn hover_highlight(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.desk.hovered_highlight = index;
        cx.notify();
    }

    pub fn hover_word(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.desk.hovered_word = index;
        cx.notify();
    }

    pub fn scroll_book_to_end(&self) {
        self.lists.book_scroll.scroll_to_bottom();
    }

    /// The end of the message toast: by its time, by Dismiss, or by a click on it. An Undo of
    /// a deleted highlight that waited for this end shows now.
    pub fn dismiss_message(&mut self, cx: &mut Context<Self>) {
        self.drop_message(cx);
        self.show_waiting_undo(cx);
    }

    /// Takes the message toast away. An Undo that waits goes on waiting.
    pub(crate) fn drop_message(&mut self, cx: &mut Context<Self>) {
        self.desk.message_seq += 1;
        self.state.notices.message = None;
        self.state.book.undo_toast_ended();
        // The added view ends with its toast: the sort of the user comes back.
        if self.state.end_added() {
            self.refresh(cx);
        }
        cx.notify();
    }

    /// If no message shows, the newest Undo of a deleted highlight that waits shows in its
    /// toast again (`ViewState::take_waiting_undo`). Under a reader it goes on waiting
    /// ([`Self::hold_undo_under_reader`]).
    pub(crate) fn show_waiting_undo(&mut self, cx: &mut Context<Self>) {
        if self.under_reader() {
            return;
        }
        if let Some(waiting) = self.state.take_waiting_undo() {
            self.undo_shown(waiting.undo, waiting.error, cx);
        }
    }

    /// If a reader or a comic covers the window, an Undo that a failure touched waits until it
    /// closes: else the time of its toast ends unseen (`BookState::hold_undo`).
    pub(crate) fn hold_undo_under_reader(&mut self, cx: &mut Context<Self>) {
        if self.under_reader()
            && self.state.undo_offered(self.desk.message_seq)
            && self.state.book.hold_undo()
        {
            self.drop_message(cx);
        }
    }

    fn under_reader(&self) -> bool {
        self.reader.is_some() || self.comic.is_some()
    }

    /// Shows the toast that offers `undo` now: with `error`, the error of its last try, or
    /// with the message of the delete.
    pub(crate) fn show_undo(
        &mut self,
        undo: UndoDelete,
        error: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.state.say_undo(&undo, error.as_deref());
        self.undo_shown(undo, error, cx);
    }

    /// Starts the toast of `undo`, whose message the notices hold.
    fn undo_shown(&mut self, undo: UndoDelete, error: Option<String>, cx: &mut Context<Self>) {
        self.message_shown(cx);
        let seq = self.desk.message_seq;
        self.state.book.offer_undo_again(undo, error, seq);
        cx.notify();
    }

    /// The end of "Send to device": the toast says what the send did. If the send copied a
    /// book, the toast offers "Eject device", which takes the focus at the next frame: the
    /// device adds the book only after an eject (`BookSentEject.dc.html`).
    pub fn sent_to_device(&mut self, report: ryn_api::SendReport) {
        let copied = ryn_view::sync::send_offers_eject(&report);
        self.state.apply_send_to_device(report);
        self.desk.focus_offer = self.state.offer_eject(copied);
    }

    /// "Eject device" of the toast after a send takes the focus after the frame that draws
    /// it. The control that had the focus (More actions of the page of the book) gets it
    /// back when the toast closes or the eject ends.
    pub(crate) fn focus_eject_offer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.desk.focus_offer) || !self.state.eject_offered() {
            return;
        }
        self.desk.offer_back = window.focused(cx);
        cx.defer_in(window, |this, window, _| {
            if this.state.eject_offered() {
                window.focus(&this.focus.toast_eject);
            }
        });
    }

    /// "Eject device" of the toast: the same eject as the Sync screen. The toast then says
    /// "Ejecting the device…", and at the end that the device can be unplugged, with
    /// Dismiss only. The button goes in this frame, so the focus goes back at once to the
    /// control that had it before the toast: else it falls to the window ("Readwyn frame")
    /// and stays there while the eject waits for a write. If the alert of a write asks
    /// first, the focus comes back at the end of the eject (`Self::ejected`).
    fn eject_from_toast(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.sync.eject_offer = None;
        let back = self.desk.offer_back.take();
        if let Some(back) = &back {
            window.focus(back);
        }
        self.eject_device_from(Some(EjectFrom::Toast(back)), window, cx);
        // Without the alert, the focus is back already: the end of the eject does not take
        // it from a control that the reader went to meanwhile.
        if !self.state.sync.eject_alert {
            self.desk.eject_from = None;
        }
    }

    /// Dismiss or Escape on the toast: it closes, and the focus goes back where it was
    /// before "Eject device" of the toast took it.
    fn close_toast(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let offered = self.state.eject_offered();
        self.state.sync.eject_offer = None;
        self.dismiss_message(cx);
        if let Some(back) = self.desk.offer_back.take().filter(|_| offered) {
            window.focus(&back);
        }
    }

    pub(crate) fn anchor(
        &self,
        button: impl IntoElement,
        menu: Option<AnyElement>,
        top: f32,
        right: bool,
    ) -> Div {
        let mut wrapper = div().relative().flex_none().child(button);
        if let Some(menu) = menu {
            let spot = div().absolute().top(px(top)).size_0();
            let spot = if right { spot.right_0() } else { spot.left_0() };
            wrapper = wrapper.child(
                spot.child(
                    deferred(
                        anchored()
                            .anchor(if right {
                                Corner::TopRight
                            } else {
                                Corner::TopLeft
                            })
                            .snap_to_window_with_margin(px(8.))
                            .child(menu),
                    )
                    .with_priority(2),
                ),
            );
        }
        wrapper
    }

    /// A wrapper that anchors a menu `gap` px under the bottom of `field`, on its left
    /// edge. The menu follows the field when the field grows (a well of chips on two
    /// rows).
    pub(crate) fn anchor_below(
        &self,
        field: impl IntoElement,
        menu: Option<AnyElement>,
        gap: f32,
    ) -> Div {
        let mut wrapper = div().relative().flex_none().child(field);
        if let Some(menu) = menu {
            wrapper = wrapper.child(
                div().absolute().bottom(px(-gap)).left_0().size_0().child(
                    deferred(
                        anchored()
                            .anchor(Corner::TopLeft)
                            .snap_to_window_with_margin(px(8.))
                            .child(menu),
                    )
                    .with_priority(2),
                ),
            );
        }
        wrapper
    }

    /// A wrapper that anchors a menu `gap` px under the bottom of `button`, or `gap` px over
    /// its top if the window has no room for the menu under the button and has room over
    /// it. The menu never covers its button: a button low in a sheet, or a button whose
    /// label takes two lines (Tamil "Change cover" under a fetched cover), has its menu over
    /// it. `measured` keeps the bounds of the button in the last frame; until a frame
    /// measured it, the menu opens under the button as with [`Self::anchor_below`].
    pub(crate) fn anchor_below_or_over(
        &self,
        button: impl IntoElement,
        menu: Option<AnyElement>,
        gap: f32,
        measured: &Measured,
    ) -> Div {
        let open = menu.is_some();
        let height = measured.get().map(|b| f32::from(b.size.height));
        let wrapper = match (menu, height) {
            (Some(menu), Some(height)) => div().relative().flex_none().child(button).child(
                // The spot is `gap` px over the button. The menu hangs `gap` px under the
                // button; if it does not fit there, GPUI switches it to end at the spot.
                div().absolute().top(px(-gap)).left_0().size_0().child(
                    deferred(
                        anchored()
                            .anchor(Corner::TopLeft)
                            .offset(gpui::point(px(0.), px(height + 2. * gap)))
                            .child(menu),
                    )
                    .with_priority(2),
                ),
            ),
            (menu, _) => self.anchor_below(button, menu, gap),
        };
        // A new size of the button places the menu again in the next frame.
        let measured = measured.clone();
        wrapper.on_children_prepainted(move |bounds, window, _| {
            let now = bounds.first().copied();
            if measured.replace(now) != now && open {
                window.on_next_frame(|window, _| window.refresh());
            }
        })
    }

    /// The greatest height of a menu of [`Self::anchor_below_or_over`]: the larger of the
    /// rooms under and over the button, less 8 px at the edge of the window.
    pub(crate) fn room_below_or_over(window: &Window, gap: f32, measured: &Measured) -> f32 {
        let height = f32::from(window.viewport_size().height);
        let room = match measured.get() {
            Some(button) => f32::from(button.top()).max(height - f32::from(button.bottom())) - gap,
            None => height - 8.,
        };
        (room - 8.).max(0.)
    }

    /// A button with its menu above it: the menu ends `above` px over the top of the
    /// button. The Voice field of the edit details sheet sits low in the sheet, so its
    /// menu opens upwards, 6 px over the label of the field.
    pub(crate) fn anchor_above(
        &self,
        button: impl IntoElement,
        menu: Option<AnyElement>,
        above: f32,
    ) -> Div {
        let mut wrapper = div().relative().flex_none().child(button);
        if let Some(menu) = menu {
            wrapper = wrapper.child(
                div().absolute().top(px(-above)).left_0().size_0().child(
                    deferred(
                        anchored()
                            .anchor(Corner::BottomLeft)
                            .snap_to_window_with_margin(px(8.))
                            .child(menu),
                    )
                    .with_priority(2),
                ),
            );
        }
        wrapper
    }

    /// The backdrop of an open menu: it covers the window, and a press on it with the left
    /// or the right button closes the menu. A menu takes the first click outside it: the
    /// click only closes the menu, as the menus of macOS and GNOME do. The Filter panel of
    /// the library is different: [`Self::over_filter_panel`].
    pub(crate) fn menu_backdrop(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.desk.menu?;
        Some(
            deferred(
                div()
                    .id("menu-backdrop")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _: &MouseDownEvent, _, cx| this.close_menu(cx)),
                    )
                    // A right click outside the menu closes it too, as the menus of the
                    // systems do.
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _: &MouseDownEvent, _, cx| this.close_menu(cx)),
                    ),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }

    pub(crate) fn render_toast(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.render_toast_over(t, window, false, cx)
    }

    /// The toasts: the held toasts, oldest first, then the message toast, 8 px apart, in one column
    /// at the spot of the toast (`LibraryToastStack.dc.html`). A message never hides a held
    /// toast. `over_sheet` is true while a sheet or an alert is open: the toasts then show at the
    /// top of the window, so that they never cover the buttons at the foot of the sheet
    /// (`SyncReviewToast.dc.html`, [`toast_spot`]).
    pub(crate) fn render_toast_over(
        &self,
        t: &Theme,
        window: &Window,
        over_sheet: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let held = self.render_held_toasts(t, window, cx);
        let message = self.render_message_toast(t, window, cx);
        if held.is_empty() && message.is_none() {
            return None;
        }
        let bar = self
            .state
            .selection_bar_count()
            .map(|_| self.many.bar.height());
        let spot = match toast_spot(over_sheet, bar) {
            ToastSpot::Top(top) => div().top(px(top)),
            ToastSpot::Bottom(bottom) => div().bottom(px(bottom)),
        };
        // Each toast is centred in its own row, as the message toast was alone.
        let row = |toast: AnyElement| div().flex().justify_center().child(toast);
        Some(
            spot.absolute()
                .left(px(crate::window::sidebar_width(f32::from(
                    window.viewport_size().width,
                ))))
                .right_0()
                .flex()
                .flex_col()
                .gap(px(crate::window::toast_stack::TOAST_GAP))
                .children(held.into_iter().map(row))
                .children(message.map(|toast| row(toast.into_any_element())))
                .into_any_element(),
        )
    }

    /// The message toast: the message of `info`, `error`, or `checked`, or the busy line
    /// of a call (`LibraryAdded.dc.html`).
    fn render_message_toast(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let ryn_view::state::Toast {
            text,
            error,
            busy,
            checked,
        } = self.state.toast()?;
        // The count and the meter of "Add books" (`LibraryAddProgress.dc.html`).
        let (text, meter) = self.add_progress_parts(t, busy, text);
        self.desk
            .toast_focused
            .set(self.focus.toast.contains_focused(window, cx));
        // `.toast`: 8 px in, 14 px on the left, 12 px between its parts; a message has
        // "Dismiss" (`LibraryAdded.dc.html`), and books that came in have a check.
        const WIDTH: f32 = 640.;
        const PAD_LEFT: f32 = 14.;
        const PAD: f32 = 8.;
        const GAP: f32 = 12.;
        const DISMISS: f32 = 68.;
        const METER: f32 = crate::import::progress::ADD_METER_WIDTH;
        let body = &t.text.body;
        let edge = t.sheet_edge.map_or(0., |e| e.width);
        // "Undo" after a deleted highlight (`book/highlights.rs`) or after "Not duplicates"
        // (`health/screen.rs`): about 60 px.
        let undo = self
            .toast_undo(t, cx)
            .or_else(|| self.health_toast_undo(t, cx));
        // "Show in Finder" after an export of the Notebook (`notebook/screen.rs`): about
        // 110 px.
        let reveal = self.toast_reveal(t, cx);
        // "Eject device" after a send (`BookSentEject.dc.html`): about 120 px.
        let eject = (!busy && self.state.eject_offered()).then(|| {
            ui::button("toast-eject", Kind::Normal)
                .size(Size::Small)
                .icon(Icon::Eject)
                .label(ryn_text::text!("sync-screen-eject-device"))
                .build(t)
                .debug_selector(|| "toast-eject".into())
                .track_focus(&self.focus.toast_eject)
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    this.eject_from_toast(window, cx)
                }))
        });
        let offers = eject.is_some();
        // "Shapes, not only colours": an error says "Error" with its icon, and the message
        // is in the ink colour (`.toast.err .eh`, `LibraryShapes.dc.html`).
        let marked = error && crate::a11y::shapes(cx);
        // While the tabs of the review of a sync wait for the read of the device, the busy
        // toast shows and says nothing: the tab has the focus, and otherwise Orca says
        // "Reading the device…" in place of the tab.
        let quiet = busy
            && self
                .state
                .sync
                .dialog
                .as_ref()
                .is_some_and(|d| d.turning.is_some());
        let spoken = if quiet {
            gpui::A11y::hidden()
        } else {
            gpui::A11y::new(if error {
                gpui::Role::Alert
            } else {
                gpui::Role::Status
            })
            .label(if marked {
                format!("{} {text}", ryn_text::text!("window-toast-error"))
            } else {
                text.to_string()
            })
            .live(if error {
                gpui::Live::Assertive
            } else {
                gpui::Live::Polite
            })
        };
        let parts = if busy { 0. } else { GAP + DISMISS }
            + if checked { 16. + GAP } else { 0. }
            + if undo.is_some() { 60. + GAP } else { 0. }
            + if reveal.is_some() { 110. + GAP } else { 0. }
            + if offers { 120. + GAP } else { 0. }
            + if marked { 64. + GAP } else { 0. }
            + if meter.is_some() { METER + GAP } else { 0. };
        // A toast that holds its text on one line is as wide as the text. A longer text
        // gets the full width, so the toast measures its height at that width.
        let long = !ui::fits(
            window,
            &text,
            body.family,
            body.size,
            body.weight,
            WIDTH - PAD_LEFT - PAD - 2. * edge - parts,
        );
        Some(
            ui::menu_list(t, "toast")
                .debug_selector(|| "toast".into())
                .track_focus(&self.focus.toast)
                .no_tab()
                .on_hover(cx.listener(|this, hovered: &bool, _, _| {
                    this.desk.toast_hovered = *hovered;
                }))
                // A screen reader speaks each toast; an error at once. The toast says its
                // message once, as its name: the parts in it are not live, or each named
                // part ("Dismiss") would be spoken as it shows.
                .a11y(spoken)
                .flex_row()
                .items_center()
                .gap(px(GAP))
                .min_w_0()
                .max_w(px(WIDTH))
                .when(long, |d| d.w(px(WIDTH)))
                .rounded(px(12.))
                .pl(px(PAD_LEFT))
                .pr(px(if busy { PAD_LEFT } else { PAD }))
                .py(px(PAD))
                .when(busy, |d| d.py(px(12.)))
                .when(error && !marked, |d| d.text_color(c(t.colors.negative)))
                .when(marked, |d| {
                    d.child(
                        div()
                            .a11y(not_live())
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(c(t.colors.negative))
                            .child(icon(Icon::Error, 16., c(t.colors.negative)))
                            .child(ryn_text::text!("window-toast-error")),
                    )
                })
                .when(checked, |d| {
                    d.child(
                        icon(Icon::Check, 16., c(t.colors.positive))
                            .debug_selector(|| "toast-check".into()),
                    )
                })
                .child(
                    div()
                        .a11y(not_live())
                        .debug_selector(|| "toast-text".into())
                        .flex_1()
                        .min_w_0()
                        .child(text),
                )
                .children(meter.map(|m| div().flex_none().a11y(not_live()).child(m)))
                .children(undo.map(|undo| div().flex_none().a11y(not_live()).child(undo)))
                .children(reveal.map(|reveal| div().flex_none().a11y(not_live()).child(reveal)))
                .children(eject.map(|eject| div().flex_none().a11y(not_live()).child(eject)))
                .when(!busy, |d| {
                    d.child(
                        div().flex_none().a11y(not_live()).child(
                            ui::button("toast-dismiss", Kind::Ghost)
                                .size(Size::Small)
                                .label(ryn_text::text!("window-toast-dismiss"))
                                .build(t)
                                .debug_selector(|| "toast-dismiss".into())
                                .flex_none()
                                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                    cx.stop_propagation();
                                    this.close_toast(window, cx)
                                })),
                        ),
                    )
                })
                // Escape in the toast that offers "Eject device" closes it, as
                // Dismiss does (`BookSentEject.dc.html`).
                .when(offers, |d| {
                    d.key_context(crate::ui::MENU_CONTEXT)
                        .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, window, cx| {
                            this.close_toast(window, cx)
                        }))
                })
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.dismiss_message(cx))),
        )
    }

    /// The top strip of a screen without a toolbar (the welcome): 52 px, empty. On
    /// Linux it moves the window and has the window controls at its right end, where a
    /// toolbar has them (`crate::chrome`).
    pub(crate) fn empty_toolbar(&self, t: &Theme) -> Div {
        crate::chrome::drag_area(div())
            .h(px(TOOLBAR_HEIGHT))
            .flex_none()
            .flex()
            .items_center()
            .justify_end()
            .pr(px(24.))
            .children(crate::chrome::bar_controls(
                t,
                self.chrome,
                crate::chrome::Set::All,
            ))
    }

    pub(crate) fn page(&self, _t: &Theme) -> Div {
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
    }
}

/// A part of a live toast that a screen reader does not speak as it shows: the toast says
/// its message itself.
pub(crate) fn not_live() -> gpui::A11y {
    gpui::A11y::new(gpui::Role::GenericContainer).live(gpui::Live::Off)
}

/// Where the toast shows: its distance from the top or from the bottom of the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ToastSpot {
    Top(f32),
    Bottom(f32),
}

/// The distance of the toast from the top of the window while a sheet is open. The
/// sheets start 32 px or more from the top, and the title of a sheet 20 px under its
/// top edge: the toast covers no title and no button of the sheet.
pub(crate) const TOAST_OVER_SHEET_TOP: f32 = 4.;

/// Where the toast shows. While a sheet or an alert is open (`over_sheet`), at the top of
/// the window, [`TOAST_OVER_SHEET_TOP`] (4 px) from the top edge (`SyncReviewToast.dc.html`):
/// at the bottom it would cover the buttons at the foot of the sheet, and a
/// click meant for "Dismiss" could land on "Apply" when the toast hides. Else 24 px over
/// the bottom, or 12 px over the selection bar while it shows (`bar`: its height,
/// `many/sheet.rs`).
pub(crate) fn toast_spot(over_sheet: bool, bar: Option<f32>) -> ToastSpot {
    if over_sheet {
        ToastSpot::Top(TOAST_OVER_SHEET_TOP)
    } else if let Some(height) = bar {
        ToastSpot::Bottom(crate::many::sheet::BAR_BOTTOM + height + 12.)
    } else {
        ToastSpot::Bottom(24.)
    }
}

#[cfg(test)]
#[path = "toast_tests.rs"]
mod tests;
