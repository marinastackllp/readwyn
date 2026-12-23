//! The library window. It draws the view state, turns clicks into backend calls, and
//! runs every backend call off the main thread.
//!
//! The window is the sidebar and one screen. Each screen is in its own module and follows
//! its preview in the Readwyn design system.

pub(crate) use std::path::PathBuf;
pub(crate) use std::sync::Arc;
pub(crate) use std::time::Duration;

pub(crate) use gpui::{
    AnyElement, App, ClickEvent, ClipboardItem, Context, Corner, Div, Entity, FocusHandle,
    Focusable, FontWeight, KeyBinding, ListAlignment, ListState, MouseButton, MouseDownEvent,
    PathPromptOptions, ScrollHandle, SharedString, Stateful, Subscription, Task, Window, actions,
    anchored, deferred, div, prelude::*, px,
};
pub(crate) use ryn_api::{
    Annotation, ApiResult, Appearance, Backend, BookDetail, BookId, LibraryId, ReadingStatus,
    SortKey, StatusFilter, SyncDirection, WordBook,
};
pub(crate) use ryn_view::state::{self, BookTab, FacetKind, Layout, Screen, ViewState};

pub(crate) use crate::app_icon;
pub(crate) use crate::assets::{Icon, icon};
pub(crate) use crate::background;
pub(crate) use crate::book::actions::{AnnotationsDialog, ContextView, DialogItem};
pub(crate) use crate::comic::{ComicEvent, ComicView};
pub(crate) use crate::input::{InputEvent, TextInput};
pub(crate) use crate::job_notice;
pub(crate) use crate::reader::{ReaderEvent, ReaderView};
pub(crate) use crate::sheet;
pub(crate) use crate::theme::{self, Theme};
pub(crate) use crate::ui::{self, Kind, Size, TextStyled, c};

pub(crate) mod cover_stack;
mod desk;
pub(crate) mod prelude;
pub(crate) mod quit;
pub(crate) mod sidebar;
mod switcher;
pub(crate) mod toast;
pub(crate) use toast::Measured;
mod toast_stack;

actions!(readwyn_dialog, [CloseDialog, ReadPrivately]);

pub const DIALOG_CONTEXT: &str = "AnnotationsDialog";
pub const SYNC_CONTEXT: &str = "SyncDialog";

pub use crate::edit::sheet::{EDIT_CONTEXT, EditDetails};
pub(crate) use desk::{
    EjectFrom, Library3dHost, WindowFocus, WindowInputs, WindowLists, WindowSession, WindowWatches,
};
pub use desk::{LibraryDesk, LibraryMenu, Menu, MenuSpot};

/// How often the window asks again for the card of year in review, and looks if Stats shows the
/// figures of another day. It does so also when it becomes active. So the card and Stats follow
/// the day while the app stays open.
pub const REVIEW_CARD_CHECK: Duration = Duration::from_secs(15 * 60);

/// The pause in the typing of the search after which the status of the results speaks
/// (`LibraryWindow::search_typed`): as long as the pause of the find bar of the reader.
pub const SEARCH_PAUSE: Duration = Duration::from_millis(600);

pub fn bindings() -> Vec<KeyBinding> {
    let mut bindings = vec![
        crate::keys::binding("escape", CloseDialog, Some(DIALOG_CONTEXT)),
        crate::keys::binding("escape", CloseDialog, Some(SYNC_CONTEXT)),
        crate::keys::binding("escape", CloseDialog, Some(sheet::ALERT_CONTEXT)),
        crate::keys::binding(
            "escape",
            CloseDialog,
            Some(crate::import::sheet::IMPORT_CONTEXT),
        ),
        crate::keys::binding(
            "escape",
            CloseDialog,
            Some(crate::covers::sheet::COVERS_CONTEXT),
        ),
        crate::keys::binding(
            "escape",
            CloseDialog,
            Some(crate::health::fetch_sheet::DETAILS_CONTEXT),
        ),
        crate::keys::binding(
            "escape",
            crate::intro::CloseIntro,
            Some(crate::intro::INTRO_CONTEXT),
        ),
        crate::keys::binding("alt-cmd-r", ReadPrivately, None),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    bindings.extend(crate::edit::sheet::edit_bindings());
    bindings.extend(crate::many::sheet::bindings());
    bindings
}

/// The width of the sidebar (`.side`, `size.sidebar`).
pub const SIDEBAR_WIDTH: f32 = 236.0;
/// The width of the rail (`.side.rail`, `LibraryLarger175.dc.html`): the sidebar of a
/// layout narrower than [`RAIL_BELOW`], with Larger text at 175 % and 200 %.
pub const RAIL_WIDTH: f32 = 56.0;
/// Under this width of layout (800 px), the sidebar is the rail
/// (`LibraryWindow::render_rail`). Without Larger text no window is so narrow.
pub const RAIL_BELOW: f32 = 800.0;

/// The width of the sidebar in a layout `width` px wide: the rail under [`RAIL_BELOW`].
pub fn sidebar_width(width: f32) -> f32 {
    if width < RAIL_BELOW {
        RAIL_WIDTH
    } else {
        SIDEBAR_WIDTH
    }
}
/// The height of a toolbar (`.tb`, `.rtb`, `size.toolbar`): the toolbar of each screen,
/// the top of the sidebar, and the top bar of the reader.
pub const TOOLBAR_HEIGHT: f32 = 52.0;
/// The window has no title bar. macOS draws the three window controls this far from
/// the window's top left corner (`size.controls-inset-x`; 19 px down): in the middle of
/// the 52 px strip at the top of the sidebar and of the reader's top bar.
pub const CONTROLS_INSET: (f32, f32) = (20.0, 19.0);
/// The width and height of the three window controls of macOS 26: 14 px circles, 23 px
/// apart.
pub const CONTROLS_SIZE: (f32, f32) = (60.0, 14.0);
/// The room at the start of the top bar of the reader and of the comic reader, after its
/// 16 px padding. On macOS the window controls take it, and the back button starts 16 px
/// after them. The system draws the controls at their size under the `zoom` of Larger
/// text, so their room is smaller by the zoom in the units of the layout
/// (`ReaderLarger200.dc.html`). On Linux and Windows the controls are at the end of the bar
/// (`crate::chrome`), and the back button starts 20 px in (`.rtb`).
pub fn bar_lead(zoom: f32) -> f32 {
    if !cfg!(target_os = "macos") {
        4.0
    } else {
        (CONTROLS_INSET.0 + CONTROLS_SIZE.0) / zoom.max(1.0)
    }
}

/// The strip at the top of the window that macOS drags the window by: the area of the
/// hidden title bar.
pub const TITLE_BAR_HEIGHT: f32 = 32.0;

/// Whether a mouse down at `y` (from the window top) is a double click in the title bar
/// strip. macOS then zooms the window, or does what System Settings says.
pub fn is_title_bar_double_click(y: f32, click_count: usize) -> bool {
    click_count == 2 && y < TITLE_BAR_HEIGHT
}

/// The padding of a page (`space-6`, `space-7`).
pub const PAGE_PAD_Y: f32 = 40.0;
pub const PAGE_PAD_X: f32 = 52.0;

pub struct LibraryWindow {
    pub(crate) backend: Arc<dyn Backend>,
    /// The window chrome of Linux at this frame (`crate::chrome`): nothing on macOS.
    pub(crate) chrome: crate::chrome::Chrome,
    pub state: ViewState,
    pub(crate) inputs: WindowInputs,
    pub(crate) focus: WindowFocus,
    pub(crate) watches: WindowWatches,
    pub desk: LibraryDesk,
    pub(crate) lists: WindowLists,
    pub(crate) session: WindowSession,
    pub(crate) library3d_host: Library3dHost,
    pub reader: Option<Entity<ReaderView>>,
    /// The page reader, while a comic is open in it.
    pub comic: Option<Entity<ComicView>>,
    /// The 3D library, while the user is in it, and while the book screen or the reader
    /// shows a book that the user took out of it.
    pub library3d: Option<Entity<crate::library3d::Library3dView>>,
    /// The covers of the books, as the grid and the list draw them. It keeps only the
    /// covers drawn lately.
    pub(crate) covers: Entity<crate::images::RecentImages>,
    pub(crate) annotations: Option<AnnotationsDialog>,
    pub(crate) edit: Option<crate::edit::sheet::EditSheet>,
    pub(crate) many: crate::many::sheet::ManyState,
    pub(crate) omnibus: crate::omnibus::sheet::OmnibusState,
    pub(crate) book: crate::book::screen::BookScreen,
    pub(crate) notebook: crate::notebook::screen::NotebookScreen,
    pub(crate) import: Option<crate::import::sheet::ImportSheet>,
    pub(crate) device_import: Option<crate::import::device_sheet::DeviceImportSheet>,
    pub(crate) smart: Option<crate::smart::sheet::SmartSheet>,
    /// The first run or the introduction of Help, while it shows.
    pub intro: Option<crate::intro::IntroSheet>,
}

impl Focusable for LibraryWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.main.clone()
    }
}

pub(crate) fn plain_text(html: &str) -> String {
    ryn_api::details::description_text(html)
}

impl LibraryWindow {
    pub fn new(
        backend: Arc<dyn Backend>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> LibraryWindow {
        // The Settings and About windows that the app menu opens use the same backend.
        crate::shared::set_backend(backend.clone(), cx);
        crate::fonts::load_from(backend.clone(), cx);
        let inputs = WindowInputs::new(cx);
        let hub = crate::shared::hub(cx);
        let subscriptions = vec![
            // A change in the Settings window shows here at once.
            cx.subscribe_in(
                &hub,
                window,
                |this, _, change: &crate::shared::Change, window, cx| {
                    // "Import from calibre…" of Settings opens its sheet here: the window
                    // comes to the front of Settings, so that the focus and the screen
                    // reader go into the sheet.
                    // "Open" of Settings › Libraries also brings the window to the front.
                    if matches!(
                        change,
                        crate::shared::Change::ImportCalibre
                            | crate::shared::Change::OpenLibrary(_)
                    ) {
                        window.activate_window();
                    }
                    this.on_shared_change(change, cx)
                },
            ),
            // Escape closes the overlay of a drop (`import/file_drop.rs`).
            Self::drop_escape(window, cx),
            cx.subscribe(
                &inputs.search,
                |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Changed(text) => {
                        this.state.type_search(text);
                        this.search_typed(cx);
                        this.refresh(cx);
                    }
                    InputEvent::Submitted(_) => this.open_search_result(None, cx),
                },
            ),
            cx.subscribe(&inputs.author_find, |this, _, event: &InputEvent, cx| {
                let (InputEvent::Changed(text) | InputEvent::Submitted(text)) = event;
                this.state.library.filter_panel.author_find = text.clone();
                cx.notify();
            }),
            cx.subscribe(&inputs.tag_find, |this, _, event: &InputEvent, cx| {
                let (InputEvent::Changed(text) | InputEvent::Submitted(text)) = event;
                this.state.library.filter_panel.tag_find = text.clone();
                cx.notify();
            }),
            cx.subscribe(&inputs.shelf_name, |this, _, event: &InputEvent, cx| {
                if let InputEvent::Submitted(name) = event {
                    this.add_shelf(name.clone(), cx);
                }
            }),
            cx.subscribe(
                &inputs.review,
                |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Changed(_) => this.review_changed(cx),
                    InputEvent::Submitted(_) => this.save_review(cx),
                },
            ),
            cx.subscribe(&inputs.progress, |this, _, event: &InputEvent, cx| {
                if let InputEvent::Submitted(_) = event {
                    this.save_progress(cx);
                }
            }),
            // Return in the name of the device saves it (`SyncRename.dc.html`).
            cx.subscribe_in(
                &inputs.device_name,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if let InputEvent::Submitted(_) = event {
                        this.save_device_name(window, cx);
                    }
                },
            ),
        ];
        let focus = cx.focus_handle();
        // The window opens with the focus on the search of the library: a screen reader says a
        // control, not the window alone, and the first slide of the introduction names the
        // search.
        window.focus(&inputs.search.focus_handle(cx));
        // macOS activates the app when the menu bar icon opens a `readwyn://` URL.
        let mut subscriptions = subscriptions;
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                // The file chooser of the system closed: its status has nothing more to say.
                this.desk.announcement = None;
                // A library that "Open" of Settings › Libraries showed says itself now.
                if this.desk.opened_pending.is_some() {
                    cx.notify();
                }
                this.open_urls(cx);
                // The day can change while the app is in the background.
                this.follow_day(cx);
            }
        }));
        // "Match the Mac" follows macOS while the app runs.
        subscriptions.push(cx.observe_window_appearance(window, |this, _, cx| {
            if this.state.appearance.scheme == ryn_api::Scheme::System {
                theme::apply(this.state.appearance, cx);
            }
        }));
        let state = ViewState {
            appearance: theme::appearance(cx),
            ..ViewState::default()
        };
        let mut view = LibraryWindow {
            backend,
            chrome: crate::chrome::Chrome::default(),
            state,
            inputs,
            focus: WindowFocus {
                main: focus,
                focus_reader: false,
                focus_window: false,
                focus_story: false,
                story_focus: cx.focus_handle(),
                sync_focus: cx.focus_handle(),
                sync_lines: cx.focus_handle().tab_stop(true),
                sync_eject: cx.focus_handle().tab_stop(true),
                sync_rename: cx.focus_handle().tab_stop(true),
                nav_sync: cx.focus_handle().tab_stop(true),
                device_more: cx.focus_handle().tab_stop(true),
                toast_eject: cx.focus_handle().tab_stop(true),
                sync_directions: [
                    cx.focus_handle().tab_stop(true),
                    cx.focus_handle().tab_stop(true),
                ],
                sync_cards: [
                    cx.focus_handle().tab_stop(true),
                    cx.focus_handle().tab_stop(true),
                ],
                sync_result: None,
                toast: cx.focus_handle(),
                books: cx.focus_handle().tab_stop(true),
                welcome: cx.focus_handle().tab_stop(true),
                status_tabs: cx.focus_handle(),
                layout_tabs: cx.focus_handle(),
                filter_first: cx.focus_handle().tab_stop(true),
                smart_focus_back: false,
                find_covers_focus: cx.focus_handle(),
                fetch_details_focus: cx.focus_handle(),
                quit_alert: cx.focus_handle(),
            },
            watches: WindowWatches {
                _subscriptions: subscriptions,
                _device_watch: Task::ready(()),
                _review_card_watch: Task::ready(()),
                _update_watch: Task::ready(()),
                _server_watch: Task::ready(()),
                _jobs_watch: Task::ready(()),
                _message_timer: Task::ready(()),
                _reader_subscription: None,
                _comic_subscription: None,
                _languages_poll: Task::ready(()),
                _add_poll: Task::ready(()),
            },
            desk: LibraryDesk::default(),
            lists: WindowLists {
                books_list: ListState::new(
                    0,
                    ListAlignment::Top,
                    px(crate::library::grid::OVERDRAW),
                ),
                books_list_key: None,
                series_list: ListState::new(
                    0,
                    ListAlignment::Top,
                    px(crate::library::grid::OVERDRAW),
                ),
                series_list_key: None,
                series_version: 0,
                reveal: None,
                book_scroll: ScrollHandle::new(),
                stats_scroll: ScrollHandle::new(),
                sync_scroll: ScrollHandle::new(),
                review_scroll: ScrollHandle::new(),
                health_scroll: ScrollHandle::new(),
                first_ignored: crate::ui::Drawn::default(),
            },
            session: WindowSession {
                after_open: None,
                listen_after_open: false,
                started: ryn_api::Timestamp::now(),
                run_entered: false,
                run_wait: None,
            },
            library3d_host: Library3dHost {
                _subscription: None,
                places: Default::default(),
                encoder: false,
                prepared: None,
            },
            reader: None,
            comic: None,
            library3d: None,
            covers: crate::images::RecentImages::new(cx),
            annotations: None,
            edit: None,
            many: crate::many::sheet::ManyState::new(cx),
            omnibus: crate::omnibus::sheet::OmnibusState::new(),
            book: crate::book::screen::BookScreen::new(cx),
            notebook: crate::notebook::screen::NotebookScreen::new(cx),
            import: None,
            device_import: None,
            smart: None,
            intro: None,
        };
        view.watches._device_watch = view.watch_device(cx);
        view.watches._review_card_watch = view.watch_review_card(cx);
        view.watches._update_watch = view.watch_updates(cx);
        view.watches._server_watch = view.watch_server(window, cx);
        view.watches._jobs_watch = view.watch_jobs(cx);
        view.load_crash_report(cx);
        view.load_languages(cx);
        view.reload_libraries(cx);
        view.store_at_end(cx);
        view
    }

    pub fn is_busy(&self) -> bool {
        self.state.notices.pending > 0
    }

    /// Runs `work` on a background thread, then `done` on the main thread. An error goes
    /// to the status bar.
    pub(crate) fn call<T: Send + 'static>(
        &mut self,
        busy: Option<&str>,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let shows_busy = busy.is_some();
        self.state.begin_call(busy);
        cx.notify();
        background::run(&self.backend, cx, work, move |view, result, cx| {
            view.take_reply(cx, |view, cx| {
                if let Some(value) = view.state.finish_call(shows_busy, result) {
                    done(view, value, cx);
                }
            })
        })
        .detach();
    }

    /// [`Self::call`] for a change that shows before its reply: `done` gets the
    /// result, also an error, so that it confirms the change or rolls it back. An error goes
    /// to no toast here: `done` gives the toast.
    pub(crate) fn call_result<T: Send + 'static>(
        &mut self,
        busy: Option<&str>,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, ApiResult<T>, &mut Context<Self>) + 'static,
    ) {
        let shows_busy = busy.is_some();
        self.state.begin_call(busy);
        cx.notify();
        background::run(&self.backend, cx, work, move |view, result, cx| {
            view.take_reply(cx, |view, cx| {
                view.state.end_call(shows_busy);
                done(view, result, cx);
            })
        })
        .detach();
    }

    /// [`Self::call`] for a `done` that needs the window, for example to open a sheet.
    pub(crate) fn call_in<T: Send + 'static>(
        &mut self,
        busy: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let shows_busy = busy.is_some();
        self.state.begin_call(busy);
        cx.notify();
        background::run_in(
            &self.backend,
            window,
            cx,
            work,
            move |view, result, window, cx| {
                view.take_reply(cx, |view, cx| {
                    if let Some(value) = view.state.finish_call(shows_busy, result) {
                        done(view, value, window, cx);
                    }
                })
            },
        )
        .detach();
    }

    /// Takes the reply of a call with `take`. A message that `take` gave and did not show
    /// yet starts its toast. A reply without a message leaves the toast that shows as it is.
    fn take_reply(
        &mut self,
        cx: &mut Context<Self>,
        take: impl FnOnce(&mut Self, &mut Context<Self>),
    ) {
        let seq = self.desk.message_seq;
        let given = self.state.notices.given;
        take(self, cx);
        if self.state.notices.message.is_some()
            && self.state.notices.given != given
            && self.desk.message_seq == seq
        {
            self.message_shown(cx);
        }
        cx.notify();
    }

    pub(crate) fn library(&self) -> Option<LibraryId> {
        self.state.library.current.clone()
    }

    pub fn go(&mut self, screen: Screen, cx: &mut Context<Self>) {
        self.desk.sidebar_open = false;
        let Some(loads) = self.state.screen_loads(screen) else {
            return;
        };
        self.stop_word_speech(cx);
        self.nav(cx, |s| s.go(screen));
        if loads.highlights
            && let Some(detail) = self.state.notebook.detail.clone()
        {
            self.build_highlights(&detail, cx);
        }
        if loads.notebook_books {
            self.load_notebook_books(cx);
        }
        if loads.words {
            self.load_words(cx);
        }
        if loads.device_contents {
            self.load_device_contents(cx);
        }
        if loads.stats {
            self.load_stats(cx);
        }
        if loads.health {
            self.load_health(cx);
        }
        if loads.library_3d {
            self.back_to_library_3d(cx);
        }
        if loads.series {
            self.load_series(cx);
        }
        cx.notify();
    }

    pub fn back_to_library(&mut self, cx: &mut Context<Self>) {
        let target = self.state.back_target();
        if target == Screen::Library3d && self.library3d.is_none() {
            self.go(Screen::Library, cx);
        } else {
            self.go(target, cx);
        }
    }

    /// Runs a change of the view state that goes to a place, and closes the open menu, as
    /// every change of place does. A place that does not keep the 3D library leaves it.
    pub(crate) fn nav(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut ViewState)) {
        change(&mut self.state);
        if !self.state.screen.keeps_library_3d() && self.library3d.is_some() {
            self.leave_library_3d(cx);
        }
        self.desk.menu = None;
        // A tile or a row that leaves the screen gets no event when the pointer or the
        // focus goes: its send button shows again only under the next pointer.
        self.desk.hovered_book = None;
        self.desk.focused_book = None;
    }

    pub fn toggle_menu(&mut self, menu: Menu, cx: &mut Context<Self>) {
        self.desk.toggle(menu);
        if self.desk.menu == Some(Menu::Libraries) {
            self.load_library_books(cx);
        }
        // A voice downloaded in Settings since the book showed: "Create audiobook" of the
        // "…" menu names it.
        if self.desk.menu == Some(Menu::More) && self.state.screen == Screen::Book {
            self.refresh_audiobook(cx);
        }
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.desk.menu.take().is_some() {
            cx.notify();
        }
    }

    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.desk.sidebar_open = false;
        self.open_settings_at(None, cx);
    }

    pub fn about(&mut self, cx: &mut Context<Self>) {
        self.close_menu(cx);
        crate::about::open(cx);
    }

    /// Makes `appearance` the appearance of the app, and stores it. The Dock icon
    /// follows its accent. The Settings window shows it.
    pub fn set_appearance(&mut self, appearance: Appearance, cx: &mut Context<Self>) {
        let accent_changed = self.state.apply_appearance(appearance);
        theme::apply(appearance, cx);
        if accent_changed {
            app_icon::show(appearance.accent, cx);
        }
        crate::shared::publish(crate::shared::Change::Appearance(appearance), cx);
        self.call(
            None,
            cx,
            move |backend| ryn_view::library::actions::set_appearance(backend, appearance),
            |_, (), _| {},
        );
    }
}

impl Render for LibraryWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::apply_zoom_to(window, cx, None, gpui::size(px(960.), px(640.)));
        let t = theme::active(cx);
        self.chrome = crate::chrome::Chrome::of(window, cx);
        self.tick_pulse(window);
        let top = TopLayers {
            drop_listeners: self.drop_listeners(cx),
            drop: self.render_drop(t, f32::from(window.viewport_size().width), cx),
            chrome: self.chrome,
        };
        self.follow_frame(window, cx);
        if let Some(comic) = self.comic.clone() {
            if std::mem::take(&mut self.focus.focus_reader) {
                window.focus(&comic.focus_handle(cx));
            }
            let focus = comic.read(cx).root_focus();
            let root = div().relative().size_full().child(comic);
            return self.over_book(root, &focus, t, window, top, cx);
        }
        if let Some(reader) = self.reader.clone() {
            if std::mem::take(&mut self.focus.focus_reader) {
                window.focus(&reader.focus_handle(cx));
            }
            let focus = reader.focus_handle(cx);
            // Ctrl+E in the reader closes the book and opens Edit details on its page.
            let root = div()
                .relative()
                .size_full()
                .on_action(cx.listener(|this, _: &EditDetails, _, cx| this.edit_from_reader(cx)))
                .on_action(cx.listener(
                    |this, _: &crate::reader::contents::OpenInNotebook, window, cx| {
                        this.notebook_from_reader(window, cx)
                    },
                ))
                .child(reader);
            return self.over_book(root, &focus, t, window, top, cx);
        }
        #[cfg(target_os = "macos")]
        if self.library3d.is_none() && std::mem::take(&mut self.library3d_host.encoder) {
            window.set_metal_frame_encoder(None);
        }
        if self.state.screen == Screen::Library3d
            && let Some(view) = self.library3d.clone()
        {
            // The 3D library fills the window; the window controls stay where they are.
            self.library3d_host.encoder = true;
            let toast = self.render_toast(t, window, cx);
            let quit_alert = self.render_quit_alert(t, cx);
            return div()
                .relative()
                .size_full()
                .on_mouse_down(MouseButton::Left, |event: &MouseDownEvent, window, _| {
                    if is_title_bar_double_click(f32::from(event.position.y), event.click_count) {
                        window.titlebar_double_click();
                    }
                })
                .child(view)
                .children(quit_alert)
                .children(toast)
                .children(top.edges(t))
                .into_any_element();
        }
        if self.state.stats.story.is_some() {
            // The alert is beside the story, not in it: the keys of the story turn its cards.
            return div()
                .relative()
                .size_full()
                .child(self.render_story(t, window, cx))
                .children(self.render_quit_alert(t, cx))
                .children(top.edges(t))
                .into_any_element();
        }
        self.render_desk(t, window, top, cx)
    }
}

/// The layers over each view of the window: the listeners of a file drop, the drop target,
/// and the edges that resize a window without a frame.
struct TopLayers {
    drop_listeners: AnyElement,
    drop: Option<AnyElement>,
    chrome: crate::chrome::Chrome,
}

impl TopLayers {
    fn edges(&self, t: &Theme) -> Option<AnyElement> {
        crate::chrome::edges(t, self.chrome, true)
    }
}

/// The sheets and alerts of the window. Each is `None` while it is closed.
struct Sheets {
    review: Option<AnyElement>,
    service_review: Option<AnyElement>,
    eject_alert: Option<AnyElement>,
    edit: Option<AnyElement>,
    many: Option<AnyElement>,
    merge: Option<AnyElement>,
    split: Option<AnyElement>,
    remove_selection: Option<AnyElement>,
    book_alert: Option<AnyElement>,
    audiobook_alert: Option<AnyElement>,
    /// "Discard N changes?" of the sheet of one book or of many books.
    discard: Option<AnyElement>,
    quit_alert: Option<AnyElement>,
    audiobook_voice: Option<AnyElement>,
    smart: Option<AnyElement>,
    import: Option<AnyElement>,
    covers_review: Option<AnyElement>,
    details_review: Option<AnyElement>,
    health_sheet: Option<AnyElement>,
    add_review: Option<AnyElement>,
    intro: Option<AnyElement>,
}

impl Sheets {
    /// While a sheet or an alert is open, the toast moves to the top of the window, off the
    /// buttons at the foot of the sheet (`window/toast.rs`, `toast_spot`).
    fn any_open(&self) -> bool {
        self.review.is_some()
            || self.service_review.is_some()
            || self.eject_alert.is_some()
            || self.edit.is_some()
            || self.many.is_some()
            || self.merge.is_some()
            || self.split.is_some()
            || self.remove_selection.is_some()
            || self.book_alert.is_some()
            || self.audiobook_alert.is_some()
            || self.quit_alert.is_some()
            || self.audiobook_voice.is_some()
            || self.smart.is_some()
            || self.import.is_some()
            || self.covers_review.is_some()
            || self.details_review.is_some()
            || self.health_sheet.is_some()
            || self.add_review.is_some()
            || self.intro.is_some()
    }
}

impl LibraryWindow {
    /// The work of each frame before the window draws a view: the size of the window, the
    /// focus that waits, and the state that follows the app.
    fn follow_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // "More actions" of a book fits in the window (`BookScreen::window_height`).
        self.book.window_height = f32::from(window.viewport_size().height);
        if std::mem::take(&mut self.focus.focus_window) {
            window.focus(&self.focus.main);
        }
        // The story of the card closed: the search takes the focus in this frame, not the
        // window (`Self::close_story`).
        if std::mem::take(&mut self.desk.focus_search) {
            self.focus_search(window, cx);
        }
        self.follow_window_title(window);
        self.follow_device_status();
        self.follow_pair_requests();
        self.follow_opened_library(window);
        self.follow_run(window, cx);
        self.step_prepared(window, cx);
    }

    /// The comic or the book of the reader, with the review of the file that the reader
    /// shows, the alert of a quit, and the top layers. `focus` is the focus of the book: in
    /// each frame the book takes the focus back from an element outside it, so the alert
    /// counts as a part of it.
    fn over_book(
        &mut self,
        root: Div,
        focus: &FocusHandle,
        t: &Theme,
        window: &mut Window,
        top: TopLayers,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The review of the file that the reader shows.
        let review = self.render_add_review(t, window, cx);
        let quit_alert = self.render_quit_alert(t, cx).map(|alert| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .track_focus(focus)
                .child(alert)
        });
        // "Stop and Quit" waits for the import: its busy line shows also over a book.
        let toast = (self.state.quit.stopping)
            .then(|| self.render_toast(t, window, cx))
            .flatten();
        let edges = top.edges(t);
        self.on_file_drag(root, cx)
            .children(review)
            .children(quit_alert)
            .children(toast)
            .child(top.drop_listeners)
            .children(top.drop)
            .children(edges)
            .into_any_element()
    }

    /// The sheets and alerts of the window, in the order that they render.
    fn render_sheets(&mut self, t: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Sheets {
        Sheets {
            review: self.render_review(t, window, cx),
            service_review: self.render_service_review(t, window, cx),
            eject_alert: self.render_sync_alert(t, cx),
            edit: self.render_edit(t, window, cx),
            many: self.render_many(t, window, cx),
            merge: self.render_merge(t, window, cx),
            split: self.render_split(t, window, cx),
            remove_selection: self.render_remove_selection(t, cx),
            book_alert: self.render_book_alert(t, window, cx),
            audiobook_alert: self.render_audiobook_alert(t, cx),
            discard: self
                .render_discard(t, cx)
                .or_else(|| self.render_many_discard(t, cx)),
            quit_alert: self.render_quit_alert(t, cx),
            audiobook_voice: self.render_audiobook_voice(t, window, cx),
            smart: self.render_smart_sheet(t, window, cx),
            import: self
                .render_import(t, window, cx)
                .or_else(|| self.render_device_import(t, window, cx)),
            covers_review: self.render_covers_review(t, window, cx),
            details_review: self.render_details_review(t, window, cx),
            health_sheet: self.render_health_sheet(t, window, cx),
            add_review: self.render_add_review(t, window, cx),
            intro: self.render_intro(t, window, cx),
        }
    }

    /// The sidebar (or the rail) and the screen of the place, with the sheets, the menus,
    /// and the toast over them.
    fn render_desk(
        &mut self,
        t: &Theme,
        window: &mut Window,
        top: TopLayers,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.open_held_edit(window, cx);
        self.set_focus_home(window, cx);
        // Under RAIL_BELOW the sidebar is the rail, and "Show sidebar" opens the whole
        // sidebar over the window (`LibraryLarger200.dc.html`).
        let rail = f32::from(window.viewport_size().width) < RAIL_BELOW;
        if !rail {
            self.desk.sidebar_open = false;
        }
        let sidebar = if rail {
            self.render_rail(t, cx)
        } else {
            self.render_sidebar(t, window, cx)
        };
        let sidebar_over =
            (rail && self.desk.sidebar_open).then(|| self.render_sidebar_over(t, window, cx));
        let screen = self.render_place(t, window, cx);
        // File › Libraries names the libraries of the library menu.
        let names: Vec<String> = self
            .state
            .library
            .libraries
            .iter()
            .map(|l| l.name.clone())
            .collect();
        crate::menus::show_libraries(names, cx);
        let sheets = self.render_sheets(t, window, cx);
        let backdrop = self.menu_backdrop(cx);
        // The menu of a book at the pointer (`crate::library::book_menu`).
        let library_menu = self.render_library_menu(t, cx);
        self.focus_eject_offer(window, cx);
        let toast = self.render_toast_over(t, window, sheets.any_open(), cx);
        let body = &t.text.body;
        let root = self.on_file_drag(div(), cx);
        // On Linux and Windows, F1 opens the window "Keyboard shortcuts"
        // (`crate::shortcuts`): while a screen reader reads the window, it says the keys of
        // the window in its place, as on macOS.
        let reads = window.a11y_collecting();
        let root = root
            .track_focus(&self.focus.main)
            .key_context(crate::many::sheet::WINDOW_CONTEXT);
        let root = self.with_window_actions(root, reads, cx);
        let edges = top.edges(t);
        with_go_actions(root, cx)
            .relative()
            .size_full()
            .flex()
            .bg(c(t.colors.win))
            .text_color(c(t.colors.ink))
            .font_family(body.family)
            .text_size(px(body.size))
            .line_height(px(body.line_height))
            .font_weight(FontWeight(body.weight))
            .on_mouse_down(MouseButton::Left, |event: &MouseDownEvent, window, _| {
                if is_title_bar_double_click(f32::from(event.position.y), event.click_count) {
                    window.titlebar_double_click();
                }
            })
            .child(sidebar)
            .child(screen)
            .children(sidebar_over)
            .children(sheets.review)
            .children(sheets.service_review)
            .children(sheets.edit)
            .children(sheets.many)
            .children(sheets.smart)
            .children(sheets.merge)
            .children(sheets.split)
            .children(sheets.remove_selection)
            .children(sheets.book_alert)
            .children(sheets.audiobook_alert)
            .children(sheets.audiobook_voice)
            .children(sheets.eject_alert)
            .children(sheets.import)
            .children(sheets.covers_review)
            .children(sheets.details_review)
            .children(sheets.health_sheet)
            .children(sheets.add_review)
            .children(backdrop)
            .children(library_menu)
            .children(top.drop)
            .children(sheets.intro)
            .children(sheets.discard)
            .children(sheets.quit_alert)
            .children(toast)
            .child(self.render_screen_status())
            .child(top.drop_listeners)
            .children(edges)
            .into_any_element()
    }

    /// The screen of the place that shows: the welcome while the library is empty.
    fn render_place(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.state.shows_welcome() {
            return self.render_welcome(t, cx);
        }
        match self.state.screen {
            Screen::Library => self.render_library(t, window, cx),
            Screen::Book => self.render_book(t, window, cx),
            Screen::Notebook => self.render_notebook(t, window, cx),
            Screen::Sync => self.render_sync(t, window, cx),
            Screen::Stats => self.render_stats(t, window, cx),
            Screen::Health => self.render_health(t, window, cx),
            Screen::Library3d => self.render_library(t, window, cx),
            Screen::Series => self.render_series(t, window, cx),
        }
    }

    /// The actions of the window: F1, Quit, Select All, Escape, the search, Edit details,
    /// the 3D library, Read privately, the menus, the introduction, and the files.
    fn with_window_actions(&self, root: Div, reads: bool, cx: &mut Context<Self>) -> Div {
        root
            // F1 says the keys of the window (`Self::say_window_keys`). Not UI text: the name
            // of a key.
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                let stroke = &event.keystroke;
                if stroke.key == "f1" && !stroke.modifiers.modified() {
                    this.say_window_keys(cx);
                    cx.stop_propagation();
                }
            }))
            .on_action(
                cx.listener(move |this, _: &crate::shortcuts::OpenShortcuts, _, cx| {
                    if reads {
                        this.say_window_keys(cx);
                    } else {
                        cx.propagate();
                    }
                }),
            )
            // Quit asks first while an import runs in the app, or while "Edit details" has
            // unsaved changes (`window::quit`). A Quit over a view without these actions (a
            // book, a comic, the 3D library, the story) goes to `crate::quit_may_go_on`.
            .on_action(
                cx.listener(|this, _: &crate::Quit, window, cx| this.request_quit(window, cx)),
            )
            .on_action(
                // Edit › Select All without a focused text field.
                cx.listener(|this, _: &crate::input::SelectAll, _, cx| this.select_all_books(cx)),
            )
            .on_action(
                cx.listener(|this, _: &crate::many::sheet::ClearSelection, _, cx| {
                    // The introduction takes Escape in its own key listener
                    // (`crate::intro`): a binding goes before the key listeners, so the key
                    // goes on to them.
                    if this.intro.is_some() {
                        cx.propagate();
                        return;
                    }
                    if !this.escape_to_library(cx) {
                        this.clear_selection(cx)
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &crate::FocusSearch, window, cx| {
                this.go(Screen::Library, cx);
                this.focus_search(window, cx);
            }))
            .on_action(cx.listener(|this, _: &EditDetails, window, cx| this.open_edit(window, cx)))
            .when(self.can_enter_library_3d(), |d| {
                d.on_action(cx.listener(|this, _: &crate::EnterLibrary3d, window, cx| {
                    this.enter_library_3d(window, cx)
                }))
            })
            .on_action(cx.listener(|this, _: &ReadPrivately, _, cx| {
                if this.state.can_read_privately() {
                    this.open_reader_as(true, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, _, cx| {
                // Escape closes the open menu, else the sidebar over the window.
                if this.desk.menu.take().is_none() {
                    this.desk.sidebar_open = false;
                }
                cx.notify();
            }))
            .on_action(
                cx.listener(|this, _: &crate::menus::ShowIntroduction, _, cx| {
                    crate::intro::show_again(this, cx)
                }),
            )
            // An item of the menu bar without its action is off.
            .when(self.state.server.connection.can_add_books(), |d| {
                d.on_action(
                    cx.listener(|this, _: &crate::menus::AddBooks, _, cx| this.add_books(cx)),
                )
            })
            .when(self.state.is_admin(), |d| {
                d.on_action(cx.listener(|this, _: &crate::menus::ImportCalibre, _, cx| {
                    this.open_import(None, cx)
                }))
            })
            .on_action(
                cx.listener(|this, _: &crate::menus::CloseWindow, window, cx| {
                    this.close_front(window, cx)
                }),
            )
    }
}

/// The keys that go to a place, to a library of the library menu, or to the book of the
/// cursor.
fn with_go_actions(root: Div, cx: &mut Context<LibraryWindow>) -> Div {
    root
        // On the page of a book, the key does what "Back to the library" does: the
        // library shows again with the focus on the book.
        .on_action(cx.listener(|this, _: &crate::menus::GoBack, _, cx| {
            if this.state.screen == Screen::Book {
                this.leave_book_page(cx);
            } else {
                this.back_to_library(cx);
            }
            cx.notify();
        }))
        .on_action(
            cx.listener(|this, _: &crate::menus::GoLibrary, _, cx| this.go(Screen::Library, cx)),
        )
        // The key of a place gives the focus to the screen, as the place does
        // (`Self::open_place`).
        .on_action(
            cx.listener(|this, _: &crate::menus::GoNotebook, window, cx| {
                this.open_place(Screen::Notebook, window, cx)
            }),
        )
        .on_action(cx.listener(|this, _: &crate::menus::GoStats, window, cx| {
            this.open_place(Screen::Stats, window, cx)
        }))
        .on_action(
            cx.listener(|this, _: &crate::menus::GoHealth, _, cx| this.go(Screen::Health, cx)),
        )
        .on_action(cx.listener(|this, _: &crate::menus::GoSync, _, cx| this.go(Screen::Sync, cx)))
        .on_action(cx.listener(|this, _: &crate::menus::Library1, _, cx| this.library_at(0, cx)))
        .on_action(cx.listener(|this, _: &crate::menus::Library2, _, cx| this.library_at(1, cx)))
        .on_action(cx.listener(|this, _: &crate::menus::Library3, _, cx| this.library_at(2, cx)))
        .on_action(cx.listener(|this, _: &crate::menus::Library4, _, cx| this.library_at(3, cx)))
        .on_action(cx.listener(|this, _: &crate::menus::Library5, _, cx| this.library_at(4, cx)))
        .on_action(cx.listener(|this, _: &crate::menus::Library6, _, cx| this.library_at(5, cx)))
        .on_action(cx.listener(|this, _: &crate::menus::Library7, _, cx| this.library_at(6, cx)))
        .on_action(cx.listener(|this, _: &crate::menus::Library8, _, cx| this.library_at(7, cx)))
        .on_action(cx.listener(|this, _: &crate::menus::Library9, _, cx| this.library_at(8, cx)))
        .on_action(
            cx.listener(|this, _: &crate::menus::BookMenu, window, cx| this.book_menu(window, cx)),
        )
        .on_action(cx.listener(|this, _: &crate::menus::OpenBook, _, cx| this.open_cursor_book(cx)))
}

impl LibraryWindow {
    /// Escape on a screen of a place of the sidebar other than the Library (the Notebook,
    /// Stats, Library health, Sync), with no menu open: the Library shows again, as Back
    /// (`menus::GoBack`) does, and its books take the focus. Without it, a reader goes back
    /// with eleven Shift+Tab. True if the Library shows.
    pub(crate) fn escape_to_library(&mut self, cx: &mut Context<Self>) -> bool {
        let place = matches!(
            self.state.screen,
            Screen::Notebook | Screen::Stats | Screen::Health | Screen::Sync
        );
        // A sheet, an alert, or the sidebar over the window stays: Escape is theirs.
        let open = self.desk.menu.is_some()
            || self.desk.sidebar_open
            || self.state.shows_sheet_over_screen()
            || self.state.sync.eject_alert
            || self.edit.is_some()
            || self.smart.is_some()
            || self.many.sheet.is_some()
            || self.many.remove
            || self.omnibus.merge.is_some()
            || self.omnibus.split.is_some();
        if !place || open {
            return false;
        }
        self.go(Screen::Library, cx);
        if self.state.screen != Screen::Library {
            return false;
        }
        self.book.focus_books = true;
        cx.notify();
        true
    }

    /// File › Close (⌘W): the book that is open, or else the window. The close of the
    /// window can ask first (`Self::request_close`).
    fn close_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(reader) = self.reader.clone() {
            reader.update(cx, |reader, cx| reader.close(cx));
        } else if let Some(comic) = self.comic.clone() {
            comic.update(cx, |comic, cx| comic.close(cx));
        } else {
            self.request_close(window, cx);
        }
    }
}

impl LibraryWindow {
    /// ⌘1 to ⌘9: the library at `index` of the library menu.
    fn library_at(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(library) = self.state.library.libraries.get(index) else {
            return;
        };
        let id = library.id.clone();
        if self.state.is_other_library(&id) && !self.asks_before_switch(cx) {
            self.desk.menu = None;
            self.select_library(id, cx);
        }
    }
}
