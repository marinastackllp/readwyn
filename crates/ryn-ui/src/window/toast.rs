use ryn_api::ApiError;
use ryn_view::undos::Undo;

use super::desk::ToastLeft;
use crate::input::field_acts;
use crate::window::prelude::*;

const SCREEN_STATUS_KEY: u64 = 0x7363_7265_656e_7374;
/// A new device is a new node, which a screen reader says.
const DEVICE_STATUS_KEY: u64 = 0x6465_7669_6365_0000;
const KEYS_STATUS_KEY: u64 = 0x6b65_7973_0000_0000;
const REMOTE_STATUS_KEY: u64 = 0x7265_6d6f_7465_0000;
const PAIR_STATUS_KEY: u64 = 0x7061_6972_0000_0000;
const OPENED_STATUS_KEY: u64 = 0x6f70_656e_6564_0000;
const SOURCE_STATUS_KEY: u64 = 0x736f_7572_6365_0000;
const TOAST_KEY: u64 = 0x746f_6173_7400_0000;

pub(crate) type Measured = std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>;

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

    pub(crate) fn render_screen_status(&self) -> Div {
        let name = match self.state.screen {
            Screen::Library | Screen::Library3d => {
                Some((1, ryn_text::text!("window-place-library")))
            }
            Screen::Notebook => Some((2, ryn_text::text!("window-place-notebook"))),
            Screen::Stats => Some((3, ryn_text::text!("window-place-stats"))),
            Screen::Health => Some((4, ryn_text::text!("window-place-health"))),
            Screen::Sync => Some((5, ryn_text::text!("window-place-sync"))),
            Screen::Book | Screen::Series | Screen::BookSources => None,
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
        let source = self.sources.said.as_ref().map(|(seq, words)| {
            div().a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words.clone())
                    .live(gpui::Live::Polite)
                    .key(SOURCE_STATUS_KEY.wrapping_add(*seq)),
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
            .children(source)
    }

    pub(crate) fn say_window_keys(&mut self, cx: &mut Context<Self>) {
        self.desk.keys_said += 1;
        self.desk.keys_words = self.window_keys_spoken();
        cx.notify();
    }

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
            Screen::Library | Screen::Library3d | Screen::Series | Screen::BookSources => {
                ryn_text::text!(
                    "window-keys-spoken",
                    back = back.as_str(),
                    menu = crate::keys::label("⇧F10").as_str(),
                    search = search.as_str(),
                    add = crate::keys::label("⌘O").as_str(),
                    settings = settings.as_str()
                )
            }
        }
    }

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
        let new: Vec<String> = requests
            .iter()
            .filter(|r| !self.desk.requests_heard.contains(&r.id))
            .map(|request| {
                ryn_text::text!(
                    "window-pair-request-spoken",
                    name = request.name.as_str(),
                    number = request.grouped_number(),
                    back = crate::keys::label("⇧Tab").as_str()
                )
            })
            .collect();
        if new.is_empty() {
            if requests.is_empty() {
                self.desk.request_said = None;
            }
            return;
        }
        let words = ryn_text::join_sentences(new);
        self.desk
            .requests_heard
            .extend(requests.iter().map(|r| r.id.clone()));
        self.desk.status_seq += 1;
        self.desk.request_said = Some((self.desk.status_seq, words));
    }

    /// The window takes the focus before Orca handles the key, so Orca says only "Readwyn frame".
    /// The status waits for the active window, and for the list of the books, whose count it says.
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
            // The title of another computer comes after the window first shows, and Orca does not
            // say the new name of the window.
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

    /// On Linux the portal takes seconds to show the chooser, and the reader hears nothing until
    /// then.
    pub fn say_chooser_opens(&mut self, cx: &mut Context<Self>) {
        self.desk.announcement = Some(ryn_text::text!("window-chooser-opens"));
        cx.notify();
    }

    /// Without a home, a sheet or a field that goes away leaves the focus on the window alone:
    /// there Orca says only "Readwyn frame", and the keys of the window do nothing.
    pub(crate) fn set_focus_home(&self, window: &mut Window, cx: &App) {
        let search = self.inputs.search.focus_handle(cx);
        if self.state.shows_welcome() {
            window.set_focus_home(&self.focus.welcome, &[&self.focus.main, &search]);
        } else if self.state.screen == Screen::Library {
            window.set_focus_home(&search, &[&self.focus.main, &self.focus.welcome]);
        } else if self.state.screen == Screen::BookSources {
            window.set_focus_home(self.source_focus_home(), &[&self.focus.main]);
        }
    }

    pub(crate) fn info(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.state.notices.info(message);
        self.message_shown(cx);
        cx.notify();
    }

    pub(crate) fn error(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.state.notices.error(message);
        self.message_shown(cx);
        cx.notify();
    }

    pub(crate) fn failure(
        &mut self,
        error: ApiError,
        failed: impl FnOnce(&str) -> String,
        cx: &mut Context<Self>,
    ) {
        self.state.notices.failure(error, failed);
        self.message_shown(cx);
        cx.notify();
    }

    pub(crate) fn message_shown(&mut self, cx: &mut Context<Self>) {
        self.desk.message_seq += 1;
        let is_error = self.state.notices.is_error;
        self.state.undos.toast_replaced(is_error);
        if is_error {
            self.watches._message_timer = Task::ready(());
            return;
        }
        self.hide_message_later(self.desk.message_seq, cx);
    }

    fn hide_message_later(&mut self, seq: u64, cx: &mut Context<Self>) {
        self.watches._message_timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MESSAGE_SHOWN_FOR).await;
            let _ = this.update(cx, |view, cx| {
                let notices = &view.state.notices;
                let unseen = notices.waits_for_busy()
                    || (notices.hidden_by_busy() && view.message_stays_hidden());
                if view.desk.message_seq == seq && !unseen {
                    if view.desk.toast_hovered.get() || view.desk.toast_focused.get() {
                        view.hide_message_later(seq, cx);
                    } else {
                        view.dismiss_message(cx);
                    }
                }
            });
        });
    }

    fn message_stays_hidden(&self) -> bool {
        let seq = self.desk.message_seq;
        let left = self.desk.toast_left.as_ref();
        self.state.undo_offered(seq) || left.is_some_and(|left| left.message == seq)
    }

    fn toast_undo(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let undo = self.state.offered_undo(self.desk.message_seq)?;
        Some(match undo {
            Undo::Delete(_) => self.delete_toast_undo(t, cx),
            Undo::NotDuplicates(_) => self.health_toast_undo(t, cx),
        })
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

    pub fn dismiss_message(&mut self, cx: &mut Context<Self>) {
        let seq = self.desk.message_seq;
        if let Some(comic) = &self.comic
            && let Some(error) = self.state.undo_error(seq)
        {
            comic.update(cx, |comic, cx| {
                comic.state.notices.end_of_window(error);
                cx.notify();
            });
        }
        self.drop_message(cx);
        self.show_what_waits(cx);
    }

    /// After the end of a message, or of the book over the window.
    pub(crate) fn show_what_waits(&mut self, cx: &mut Context<Self>) {
        self.show_waiting_undo(cx);
        self.show_hidden_message(cx);
    }

    pub(crate) fn end_error(&mut self, error: &str, cx: &mut Context<Self>) {
        self.state.notices.end_error(error);
        cx.notify();
    }

    /// Call it after each end of a busy line: the time of a message starts when it shows.
    pub(crate) fn show_hidden_message(&mut self, cx: &mut Context<Self>) {
        let starts_again = self.state.notices.shows_again()
            && !self.state.notices.is_error
            && self.message_stays_hidden();
        if self.state.notices.uncover() || starts_again {
            self.hide_message_later(self.desk.message_seq, cx);
        } else if !self.holds_failures() && self.state.notices.show_covered() {
            self.message_shown(cx);
        }
    }

    /// The user sees them only after the book closes, and an Undo that waits shows before them.
    fn holds_failures(&self) -> bool {
        self.under_reader() && self.state.notices.has_failures()
    }

    fn drop_message(&mut self, cx: &mut Context<Self>) {
        self.desk.message_seq += 1;
        self.state.notices.message = None;
        self.state.undos.toast_ended();
        if self.state.end_added() {
            self.refresh(cx);
        }
        cx.notify();
    }

    pub(crate) fn drop_message_for_undo(&mut self, cx: &mut Context<Self>) {
        self.state.notices.end_for_undo();
        self.drop_message(cx);
    }

    pub(crate) fn show_waiting_undo(&mut self, cx: &mut Context<Self>) {
        if self.under_reader() {
            return;
        }
        if let Some(waiting) = self.state.take_waiting_undo() {
            self.undo_shown(waiting.undo, waiting.error, cx);
        }
    }

    /// Under a reader, the time of its toast ends unseen.
    pub(crate) fn hold_undo_under_reader(&mut self, cx: &mut Context<Self>) {
        if self.under_reader()
            && self.state.undo_offered(self.desk.message_seq)
            && self.state.undos.hold()
        {
            self.drop_message_for_undo(cx);
        }
    }

    pub(crate) fn under_reader(&self) -> bool {
        self.reader.is_some() || self.comic.is_some()
    }

    pub(crate) fn show_undo(&mut self, undo: Undo, error: Option<String>, cx: &mut Context<Self>) {
        self.state.say_undo(&undo, error.as_deref());
        self.undo_shown(undo, error, cx);
    }

    fn undo_shown(&mut self, undo: Undo, error: Option<String>, cx: &mut Context<Self>) {
        self.message_shown(cx);
        let seq = self.desk.message_seq;
        self.state.undos.offer_again(undo, error, seq);
        cx.notify();
    }

    pub fn sent_to_device(&mut self, report: ryn_api::SendReport) {
        let copied = ryn_view::sync::send_offers_eject(&report);
        let notices = &mut self.state.notices;
        if notices.runs(ryn_text::text!("book-copying-to-device"))
            || notices.runs(ryn_text::text!("book-syncing-from-device"))
        {
            notices.hold(ryn_view::state::Wait::Replaceable);
        }
        self.state.apply_send_to_device(report);
        self.desk.focus_offer = self.state.offer_eject(copied);
        self.desk.focus_when_offer_waited = None;
    }

    fn follow_hidden_toast(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.toast_is_busy() {
            let places = [
                &self.focus.toast_eject,
                &self.focus.toast_undo,
                &self.focus.toast_reveal,
                &self.focus.toast_dismiss,
            ];
            let place = places
                .into_iter()
                .find(|place| place.contains_focused(window, cx))
                .cloned();
            self.leave_toast(None, window, cx);
            if let Some(place) = place {
                self.desk.toast_left = Some(ToastLeft {
                    message: self.desk.message_seq,
                    place,
                    surface: self.surface_focus(cx),
                    went_to: window.focused(cx),
                    field_acts: field_acts(window, cx),
                });
            }
        } else if self.desk.toast_left.is_some() {
            // The button can take the focus only after the frame that draws it.
            cx.defer_in(window, move |this, window, cx| {
                this.return_to_toast(window, cx)
            });
        }
    }

    fn return_to_toast(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.toast_is_busy() {
            return;
        }
        let Some(left) = self.desk.toast_left.take() else {
            return;
        };
        // The home of the focus can be the search, so the place alone does not tell who chose it.
        let search = self.inputs.search.focus_handle(cx);
        let surface = self.surface_focus(cx);
        let nowhere = [&surface, &self.focus.welcome, &search]
            .iter()
            .any(|handle| handle.is_focused(window))
            || left.went_to == window.focused(cx);
        let user_went_on = window.focus_by_user().is_some()
            || field_acts(window, cx) != left.field_acts
            || self.desk.menu.is_some();
        if nowhere
            && !user_went_on
            && left.surface == surface
            && left.message == self.desk.message_seq
            && self.focus.toast.contains(&left.place, window)
        {
            window.focus(&left.place);
        }
    }

    pub(crate) fn toast_has_focus(&self, window: &Window, cx: &App) -> bool {
        let held = self.desk.held.iter().map(|entry| &entry.focus);
        held.chain([&self.focus.toast, &self.focus.refused_note])
            .any(|focus| focus.contains_focused(window, cx))
    }

    fn toast_is_busy(&self) -> bool {
        self.state.toast().is_some_and(|toast| toast.busy)
    }

    /// The focus moves after the frame that draws the button.
    pub(crate) fn focus_eject_offer(
        &mut self,
        sheet_open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.desk.focus_offer {
            return;
        }
        let focused = window.focused(cx);
        if self.toast_is_busy() {
            self.desk.focus_when_offer_waited.get_or_insert(focused);
            return;
        }
        self.desk.focus_offer = false;
        let waited_from = self.desk.focus_when_offer_waited.take();
        if !self.state.eject_offered() {
            return;
        }
        self.desk.offer_back = None;
        if waited_from.is_some_and(|from| from != focused)
            || sheet_open
            || self.desk.menu.is_some()
            || self.types_text(window, cx)
        {
            return;
        }
        // The button "Send" of a book goes when the book is on the device.
        self.desk.offer_back = if self.focus.books.contains_focused(window, cx) {
            Some(self.focus.books.clone())
        } else {
            window.focused(cx)
        };
        cx.defer_in(window, |this, window, cx| {
            if this.state.eject_offered() && !this.types_text(window, cx) {
                window.focus(&this.focus.toast_eject);
            }
        });
    }

    /// The empty search is the home of the focus: it has the focus also if nobody types.
    fn types_text(&self, window: &Window, cx: &App) -> bool {
        let search = self.inputs.search.read(cx);
        let at_home = search.focus_handle(cx).is_focused(window) && search.text().is_empty();
        !at_home
            && window
                .context_stack()
                .iter()
                .any(|context| context.contains(crate::input::CONTEXT))
    }

    /// Call it before the focused button of the toast goes.
    pub(crate) fn leave_toast(
        &self,
        back: Option<&FocusHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.focus.toast.contains_focused(window, cx) {
            self.focus_under_toast(back, window, cx);
        }
    }

    /// While an alert, a sheet, or a menu is open, `back` and the surface are behind it.
    pub(crate) fn focus_under_toast(
        &self,
        back: Option<&FocusHandle>,
        window: &mut Window,
        cx: &App,
    ) {
        if window.focus_open_trap() {
            return;
        }
        let surface = self.surface_focus(cx);
        let back = back.filter(|back| surface.contains(back, window));
        window.focus(back.unwrap_or(&surface));
    }

    /// The root of what the window shows now: the keys work only while the focus is in it.
    pub(crate) fn surface_focus(&self, cx: &App) -> FocusHandle {
        if let Some(comic) = &self.comic {
            comic.read(cx).root_focus()
        } else if let Some(reader) = &self.reader {
            reader.focus_handle(cx)
        } else if let Some(library) = &self.library3d
            && self.state.screen == Screen::Library3d
        {
            library.focus_handle(cx)
        } else if self.state.stats.story.is_some() {
            self.focus.story_focus.clone()
        } else {
            self.focus.main.clone()
        }
    }

    /// The button goes in this frame, so the focus goes back at once: else it falls to the window
    /// ("Readwyn frame") and stays there while the eject waits for a write.
    fn eject_from_toast(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.sync.eject_offer = None;
        let back = self.desk.offer_back.take();
        self.leave_toast(back.as_ref(), window, cx);
        let back = window.focused(cx);
        self.eject_device_from(Some(EjectFrom::Toast(back)), window, cx);
    }

    fn close_toast(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let offered = self.state.eject_offered();
        self.state.sync.eject_offer = None;
        let back = self.desk.offer_back.take().filter(|_| offered);
        self.leave_toast(back.as_ref(), window, cx);
        self.dismiss_message(cx);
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
                // The spot is `gap` px over the button. If the menu does not fit under the button,
                // GPUI switches it to end at the spot.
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
        let measured = measured.clone();
        wrapper.on_children_prepainted(move |bounds, window, _| {
            let now = bounds.first().copied();
            if measured.replace(now) != now && open {
                window.on_next_frame(|window, _| window.refresh());
            }
        })
    }

    pub(crate) fn room_below_or_over(window: &Window, gap: f32, measured: &Measured) -> f32 {
        let height = f32::from(window.viewport_size().height);
        let room = match measured.get() {
            Some(button) => f32::from(button.top()).max(height - f32::from(button.bottom())) - gap,
            None => height - 8.,
        };
        (room - 8.).max(0.)
    }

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
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.render_toast_over(t, window, false, cx)
    }

    pub(crate) fn render_toast_over(
        &mut self,
        t: &Theme,
        window: &mut Window,
        over_sheet: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.follow_hidden_toast(window, cx);
        let held = self.render_held_toasts(t, window, cx);
        let refused = self.render_refused_notes(t, window, cx);
        let message = self.render_message_toast(t, window, cx);
        if held.is_empty() && refused.is_none() && message.is_none() {
            return None;
        }
        let selecting = self.state.selection_bar_count().is_some()
            || (self.state.screen == Screen::BookSources
                && !self.state.book_sources.selection.is_empty());
        let bar = selecting.then(|| self.many.bar.height());
        let left = crate::window::sidebar_width(f32::from(window.viewport_size().width));
        Some(
            toast_place(toast_spot(over_sheet, bar), left)
                .children(refused.map(toast_row))
                .children(held.into_iter().map(toast_row))
                .children(message.map(toast_row))
                .into_any_element(),
        )
    }

    fn render_message_toast(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let Some(ryn_view::state::Toast {
            text,
            error,
            busy,
            checked,
        }) = self.state.toast()
        else {
            // An element that leaves the screen gets no event when the pointer goes.
            self.desk.toast_hovered.set(false);
            return None;
        };
        let (text, meter) = self.add_progress_parts(t, busy, text);
        self.desk
            .toast_focused
            .set(self.focus.toast.contains_focused(window, cx));
        let undo = (!busy).then(|| self.toast_undo(t, cx)).flatten();
        let reveal = (!busy).then(|| self.toast_reveal(t, cx)).flatten();
        let eject = (!busy && self.state.eject_offered()).then(|| {
            ui::button("toast-eject", Kind::Normal)
                .size(Size::Small)
                .icon(Icon::Eject)
                .label(ryn_text::text!("sync-screen-eject-device"))
                .build(t)
                .debug_selector(|| "toast-eject".into())
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    this.eject_from_toast(window, cx)
                }))
        });
        let offers = eject.is_some();
        // While the tabs of the review wait for the device, the tab has the focus, and Orca would
        // say "Reading the device…" in place of the tab.
        let quiet = busy
            && self
                .state
                .sync
                .dialog
                .as_ref()
                .is_some_and(|d| d.turning.is_some());
        let buttons = [
            undo.map(|undo| (60., toast_button(&self.focus.toast_undo, undo))),
            reveal.map(|reveal| (110., toast_button(&self.focus.toast_reveal, reveal))),
            eject.map(|eject| (120., toast_button(&self.focus.toast_eject, eject))),
        ];
        let toast = ToastBox {
            text: text.into(),
            error,
            busy,
            checked,
            quiet,
            given: None,
            meter,
            buttons: buttons.into_iter().flatten().collect(),
        };
        let view = cx.entity().downgrade();
        let close = move |window: &mut Window, cx: &mut App| {
            let _ = view.update(cx, |this, cx| this.close_toast(window, cx));
        };
        Some(
            toast
                .render(
                    t,
                    window,
                    cx,
                    &self.focus.toast,
                    &self.focus.toast_dismiss,
                    close,
                )
                .on_hover(cx.listener(|this, hovered: &bool, _, _| {
                    this.desk.toast_hovered.set(*hovered);
                }))
                .when(offers, |d| {
                    d.key_context(crate::ui::MENU_CONTEXT)
                        .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, window, cx| {
                            this.close_toast(window, cx)
                        }))
                }),
        )
    }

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

/// The message of a window, or its busy line.
#[derive(Default)]
pub(crate) struct ToastBox {
    pub text: SharedString,
    pub error: bool,
    pub busy: bool,
    pub checked: bool,
    pub quiet: bool,
    /// A new number is a new node: a screen reader says the same message again.
    pub given: Option<u64>,
    pub meter: Option<AnyElement>,
    pub buttons: Vec<(f32, Div)>,
}

impl ToastBox {
    pub fn render(
        self,
        t: &Theme,
        window: &Window,
        cx: &App,
        focus: &FocusHandle,
        dismiss_focus: &FocusHandle,
        on_dismiss: impl Fn(&mut Window, &mut App) + Clone + 'static,
    ) -> Stateful<Div> {
        const PAD_LEFT: f32 = 14.;
        const PAD: f32 = 8.;
        const GAP: f32 = 12.;
        const DISMISS: f32 = 68.;
        const METER: f32 = crate::import::progress::ADD_METER_WIDTH;
        let ToastBox {
            text,
            error,
            busy,
            checked,
            quiet,
            given,
            meter,
            buttons,
        } = self;
        let body = &t.text.body;
        let edge = t.sheet_edge.map_or(0., |e| e.width);
        let marked = error && crate::a11y::shapes(cx);
        let spoken = if quiet {
            gpui::A11y::hidden()
        } else {
            let spoken = gpui::A11y::new(if error {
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
            });
            match given {
                Some(given) => spoken.key(TOAST_KEY | given),
                None => spoken,
            }
        };
        let parts = if busy { 0. } else { GAP + DISMISS }
            + if checked { 16. + GAP } else { 0. }
            + buttons.iter().map(|(width, _)| width + GAP).sum::<f32>()
            + if marked { 64. + GAP } else { 0. }
            + if meter.is_some() { METER + GAP } else { 0. };
        // A longer text gets the full width, so that the toast measures its height at that width.
        let long = !ui::fits(
            window,
            &text,
            body.family,
            body.size,
            body.weight,
            TOAST_WIDTH - PAD_LEFT - PAD - 2. * edge - parts,
        );
        let dismiss = on_dismiss.clone();
        ui::menu_list(t, "toast")
            .debug_selector(|| "toast".into())
            .track_focus(focus)
            // The toast goes with the click, and a focus on it would go too.
            .on_any_mouse_down(|_, window, _| window.prevent_default())
            .no_tab()
            .a11y(spoken)
            .flex_row()
            .items_center()
            .gap(px(GAP))
            .min_w_0()
            .max_w(px(TOAST_WIDTH))
            .when(long, |d| d.w(px(TOAST_WIDTH)))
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
            .children(buttons.into_iter().map(|(_, button)| button))
            .when(!busy, |d| {
                d.child(toast_button(
                    dismiss_focus,
                    ui::button("toast-dismiss", Kind::Ghost)
                        .size(Size::Small)
                        .label(ryn_text::text!("window-toast-dismiss"))
                        .build(t)
                        .debug_selector(|| "toast-dismiss".into())
                        .flex_none()
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            dismiss(window, cx)
                        }),
                ))
                .on_click(move |_, window, cx| on_dismiss(window, cx))
            })
    }
}

/// The place of the toasts in a window. `left` is the width of the sidebar.
pub(crate) fn toast_place(spot: ToastSpot, left: f32) -> Div {
    let place = match spot {
        ToastSpot::Top(top) => div().top(px(top)),
        ToastSpot::Bottom(bottom) => div().bottom(px(bottom)),
    };
    place
        .absolute()
        .left(px(left))
        .right_0()
        .px(px(TOAST_MARGIN))
        .flex()
        .flex_col()
        .gap(px(crate::window::toast_stack::TOAST_GAP))
}

pub(crate) fn toast_row(toast: impl IntoElement) -> Div {
    div().flex().justify_center().child(toast)
}

pub(super) fn toast_button(focus: &FocusHandle, button: Stateful<Div>) -> Div {
    div().flex_none().a11y(not_live()).child(
        button
            .track_focus(focus)
            // This handle takes the focus before the listener of the toast can prevent it.
            .on_any_mouse_down(|_, window, _| window.prevent_default()),
    )
}

/// The toast says its message itself: a screen reader must not speak its parts as they show.
pub(crate) fn not_live() -> gpui::A11y {
    gpui::A11y::new(gpui::Role::GenericContainer).live(gpui::Live::Off)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ToastSpot {
    Top(f32),
    Bottom(f32),
}

pub(crate) const TOAST_WIDTH: f32 = 640.;

pub(crate) const TOAST_MARGIN: f32 = 16.;

/// The sheets start 32 px or more from the top, and their title is 20 px lower: the toast covers no
/// title and no button.
pub(crate) const TOAST_OVER_SHEET_TOP: f32 = 4.;

/// At the bottom it would cover the buttons of a sheet, and a click meant for "Dismiss" could land
/// on "Apply" when the toast hides.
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
