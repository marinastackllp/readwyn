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
use ryn_view::failure::Try;
pub(crate) use ryn_view::failure::{Place, Step};
pub(crate) use ryn_view::long_tasks::LongTask;
pub(crate) use ryn_view::open_stores::{OpenStore, OpenStores, StoreAtEnd, Touched};
use ryn_view::reader::place::setting_not_saved;
pub(crate) use ryn_view::state::{self, BookTab, FacetKind, Layout, Screen, ViewState};
use ryn_view::store_order::StoreTurn;

pub(crate) use crate::app_icon;
pub(crate) use crate::assets::{Icon, icon};
pub(crate) use crate::background;
pub(crate) use crate::book::actions::{AnnotationsDialog, ContextView, DialogItem};
pub(crate) use crate::comic::{ComicEvent, ComicView};
pub(crate) use crate::input::{InputEvent, TextInput};
pub(crate) use crate::job_notice;
pub(crate) use crate::reader::{ReaderEvent, ReaderView};
use crate::settings::appearance_try;
pub(crate) use crate::shared::{long_tasks, open_stores};
pub(crate) use crate::sheet;
pub(crate) use crate::theme::{self, Theme};
pub(crate) use crate::ui::{self, Kind, Size, TextStyled, c};

pub(crate) mod cover_stack;
mod desk;
pub(crate) mod late;
pub(crate) mod prelude;
pub(crate) mod quit;
mod refused_notes;
pub(crate) mod sidebar;
mod switcher;
pub(crate) mod toast;
pub(crate) use toast::Measured;
mod toast_stack;
pub(crate) use toast_stack::HeldBeforeCall;
pub(crate) mod view_stores;

actions!(readwyn_dialog, [CloseDialog, ReadPrivately]);

pub const DIALOG_CONTEXT: &str = "AnnotationsDialog";
pub const SYNC_CONTEXT: &str = "SyncDialog";

pub use crate::edit::sheet::{EDIT_CONTEXT, EditDetails};
pub(crate) use desk::{
    EjectFrom, Library3dHost, WindowFocus, WindowInputs, WindowLists, WindowSession, WindowWatches,
};
pub use desk::{LibraryDesk, LibraryMenu, Menu, MenuSpot, SourceMenuSpot};

pub const REVIEW_CARD_CHECK: Duration = Duration::from_secs(15 * 60);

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

pub const SIDEBAR_WIDTH: f32 = 236.0;
pub const RAIL_WIDTH: f32 = 56.0;
pub const RAIL_BELOW: f32 = 800.0;

pub fn sidebar_width(width: f32) -> f32 {
    if width < RAIL_BELOW {
        RAIL_WIDTH
    } else {
        SIDEBAR_WIDTH
    }
}
pub const TOOLBAR_HEIGHT: f32 = 52.0;
pub const CONTROLS_INSET: (f32, f32) = (20.0, 19.0);
/// macOS 26 draws three circles of 14 px, 23 px apart.
pub const CONTROLS_SIZE: (f32, f32) = (60.0, 14.0);
/// After the 16 px padding of the bar. macOS draws the controls at their own size under the `zoom`
/// of Larger text, so their room is smaller in the units of the layout.
pub fn bar_lead(zoom: f32) -> f32 {
    if !cfg!(target_os = "macos") {
        4.0
    } else {
        (CONTROLS_INSET.0 + CONTROLS_SIZE.0) / zoom.max(1.0)
    }
}

pub const TITLE_BAR_HEIGHT: f32 = 32.0;

pub fn is_title_bar_double_click(y: f32, click_count: usize) -> bool {
    click_count == 2 && y < TITLE_BAR_HEIGHT
}

pub const PAGE_PAD_Y: f32 = 40.0;
pub const PAGE_PAD_X: f32 = 52.0;

pub struct LibraryWindow {
    pub(crate) backend: Arc<dyn Backend>,
    pub(crate) chrome: crate::chrome::Chrome,
    pub state: ViewState,
    pub(crate) inputs: WindowInputs,
    pub(crate) focus: WindowFocus,
    pub(crate) watches: WindowWatches,
    pub(crate) quit_check: quit::QuitCheck,
    pub desk: LibraryDesk,
    pub(crate) lists: WindowLists,
    pub(crate) session: WindowSession,
    pub(crate) library3d_host: Library3dHost,
    pub reader: Option<Entity<ReaderView>>,
    pub comic: Option<Entity<ComicView>>,
    pub library3d: Option<Entity<crate::library3d::Library3dView>>,
    pub(crate) covers: Entity<crate::images::RecentImages>,
    pub(crate) annotations: Option<AnnotationsDialog>,
    pub(crate) edit: Option<crate::edit::sheet::EditSheet>,
    pub(crate) many: crate::many::sheet::ManyState,
    pub(crate) omnibus: crate::omnibus::sheet::OmnibusState,
    pub(crate) book: crate::book::screen::BookScreen,
    pub(crate) notebook: crate::notebook::screen::NotebookScreen,
    pub(crate) sources: crate::book_sources::SourcesDesk,
    pub(crate) imports: crate::import::ImportSheets,
    pub(crate) smart: Option<crate::smart::sheet::SmartSheet>,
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
        let backend = crate::shared::watched(backend, cx);
        crate::shared::set_backend(backend.clone(), cx);
        crate::fonts::load_from(backend.clone(), cx);
        let inputs = WindowInputs::new(cx);
        let hub = crate::shared::hub(cx);
        let subscriptions = vec![
            cx.subscribe_in(
                &hub,
                window,
                |this, _, change: &crate::shared::Change, window, cx| {
                    if matches!(
                        change,
                        crate::shared::Change::ImportCalibre
                            | crate::shared::Change::OpenLibrary(_)
                    ) {
                        window.activate_window();
                    }
                    this.on_shared_change(change, cx);
                    this.change_came(change);
                },
            ),
            Self::watch_the_keys(window, cx),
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
        // The first focus is on the search, so that a screen reader says a control, not the window
        // alone.
        window.focus(&inputs.search.focus_handle(cx));
        // macOS activates the app when the menu bar icon opens a `readwyn://` URL.
        let mut subscriptions = subscriptions;
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.desk.announcement = None;
                if this.desk.opened_pending.is_some() {
                    cx.notify();
                }
                this.open_urls(cx);
                this.follow_day(cx);
            }
        }));
        subscriptions
            .push(cx.observe_window_appearance(window, |_, _, cx| theme::follow_system(cx)));
        // Whoever ends an error, what waits under it shows.
        subscriptions.push(cx.observe_self(|this, cx| {
            if !this.under_reader() && this.state.notices.take_ended_error() {
                this.show_what_waits(cx);
            }
        }));
        let mut state = ViewState {
            appearance: theme::appearance(cx),
            ..ViewState::default()
        };
        state.book.detail_writes = open_stores(cx).detail_writes();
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
                toast_undo: cx.focus_handle().tab_stop(true),
                toast_reveal: cx.focus_handle().tab_stop(true),
                toast_dismiss: cx.focus_handle().tab_stop(true),
                refused_note: cx.focus_handle(),
                refused_note_copy: cx.focus_handle().tab_stop(true),
                refused_note_dismiss: cx.focus_handle().tab_stop(true),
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
                replace_found: cx.focus_handle(),
                quit_alert: cx.focus_handle(),
            },
            quit_check: quit::QuitCheck::default(),
            watches: WindowWatches {
                _subscriptions: subscriptions,
                _device_watch: Task::ready(()),
                _review_card_watch: Task::ready(()),
                _update_watch: Task::ready(()),
                _server_watch: Task::ready(()),
                _jobs_watch: Task::ready(()),
                _book_queue_watch: Task::ready(()),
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
            sources: crate::book_sources::SourcesDesk::new(cx),
            imports: Default::default(),
            smart: None,
            intro: None,
        };
        view.watches._device_watch = view.watch_device(cx);
        view.watches._review_card_watch = view.watch_review_card(cx);
        view.watches._update_watch = view.watch_updates(cx);
        view.watches._server_watch = view.watch_server(window, cx);
        view.watches._jobs_watch = view.watch_jobs(cx);
        view.watches._book_queue_watch = view.watch_book_queue(cx);
        view.load_book_sources(cx);
        view.load_crash_report(cx);
        view.load_languages(cx);
        view.load_typed_details(cx);
        view.reload_libraries(cx);
        view.store_at_end(cx);
        // Not in the background: the start can open a book at once.
        let _ = view.backend.waiting_notes_come_first();
        background::send(&view.backend, cx, |backend| {
            backend.store_notes_of_last_run()
        });
        view
    }

    pub fn is_busy(&self) -> bool {
        self.state.notices.pending > 0
    }

    pub(crate) fn call<T: Send + 'static>(
        &mut self,
        busy: Option<Step>,
        failed: impl FnOnce(&str) -> String + 'static,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.state.begin_call(busy.clone());
        cx.notify();
        background::run(&self.backend, cx, work, move |view, result, cx| {
            view.take_reply(cx, |view, cx| {
                if let Some(value) = view.state.finish_call(busy, failed, result) {
                    done(view, value, cx);
                }
            })
        })
        .detach();
    }

    pub(crate) fn call_result<T: Send + 'static>(
        &mut self,
        busy: Option<Step>,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.state.begin_call(busy.clone());
        cx.notify();
        background::run(&self.backend, cx, work, move |view, result, cx| {
            view.take_reply(cx, |view, cx| {
                view.state.end_call(busy);
                done(view, result, cx);
            })
        })
        .detach();
    }

    pub(crate) fn call_in<T: Send + 'static>(
        &mut self,
        busy: Option<Step>,
        failed: impl FnOnce(&str) -> String + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.state.begin_call(busy.clone());
        cx.notify();
        background::run_in(
            &self.backend,
            window,
            cx,
            work,
            move |view, result, window, cx| {
                view.take_reply(cx, |view, cx| {
                    if let Some(value) = view.state.finish_call(busy, failed, result) {
                        done(view, value, window, cx);
                    }
                })
            },
        )
        .detach();
    }

    pub(crate) fn store_change<T: Send + 'static>(
        &mut self,
        step: Step,
        failed: impl FnOnce(&str) -> String + 'static,
        cx: &mut Context<Self>,
        touched: Touched,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let store = open_stores(cx).begin_change(touched, work);
        self.store_before_quit(step, failed, cx, store, done);
    }

    /// A newer choice holds the older one too, and its store shows how it ended.
    pub(crate) fn store_setting(
        &mut self,
        tried: Try,
        turn: StoreTurn,
        cx: &mut Context<Self>,
        store: OpenStore<ApiResult<()>>,
    ) {
        let tried = self.state.notices.begin_try(tried);
        self.store_try_before_quit(cx, store, move |view, stored, _| {
            let notices = &mut view.state.notices;
            match stored {
                _ if !turn.is_newest() => notices.replaced(&tried),
                Ok(()) => notices.saved(&tried),
                Err(error) => notices.refused(&tried, &error.message),
            }
        });
    }

    pub(crate) fn store_result<T: Send + 'static>(
        &mut self,
        busy: Option<Step>,
        cx: &mut Context<Self>,
        store: OpenStore<T>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.call_result(
            busy,
            cx,
            move |backend| store.run(backend),
            move |view, reply, cx| {
                if let Some(reply) = reply {
                    done(view, reply, cx);
                }
            },
        );
    }

    /// As [`Self::store_result`], and a quit waits for the reply: if the library refuses the store,
    /// only an open app can tell the user.
    pub(crate) fn store_result_before_quit<T: Send + 'static>(
        &mut self,
        step: Step,
        cx: &mut Context<Self>,
        store: OpenStore<T>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.await_store(Some(step), cx, store, done);
    }

    /// For a store of several fields: `done` gives the end of its `Try` to the notices.
    pub(crate) fn store_try_before_quit<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        store: OpenStore<T>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.await_store(None, cx, store, done);
    }

    fn await_store<T: Send + 'static>(
        &mut self,
        step: Option<Step>,
        cx: &mut Context<Self>,
        store: OpenStore<T>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let store = self.quit_waits_for(store, step.clone(), done);
        let run = store.clone();
        self.state.begin_call(step.clone());
        cx.notify();
        let work = move |backend: &dyn Backend| run.run_with_older(backend);
        background::run(&self.backend, cx, work, move |view, (), cx| {
            view.take_reply(cx, |view, cx| {
                view.state.end_awaited_call(step.as_ref());
                view.awaited_store_ended(&store, cx);
            })
        })
        .detach();
    }

    /// As [`Self::call`], and a quit waits for the reply.
    pub(crate) fn store_before_quit<T: Send + 'static>(
        &mut self,
        step: Step,
        failed: impl FnOnce(&str) -> String + 'static,
        cx: &mut Context<Self>,
        store: OpenStore<ApiResult<T>>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.store_result_before_quit(step, cx, store, move |view, reply, cx| match reply {
            Ok(value) => done(view, value, cx),
            Err(error) => view.state.notices.failure(error, failed),
        });
    }

    /// As [`Self::call`] for the start of a job, and a quit waits for its answer.
    pub(crate) fn start_job<T: Send + 'static>(
        &mut self,
        step: Step,
        failed: impl FnOnce(&str) -> String + 'static,
        cx: &mut Context<Self>,
        start: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let store = open_stores(cx).begin_change(Touched::default(), start);
        self.store_before_quit(step, failed, cx, store, done);
        self.limit_last_awaited();
    }

    /// For the reply of a store that a quit waits for: the check of the quit already updates the
    /// window.
    pub(crate) fn after_update_in(
        window: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let view = cx.entity();
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                view.update(cx, |view, cx| then(view, window, cx))
            });
        });
    }

    pub(crate) fn store_in<T: Send + 'static>(
        &mut self,
        busy: Option<Step>,
        failed: impl FnOnce(&str) -> String + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
        store: OpenStore<ApiResult<T>>,
        done: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.call_in(
            busy,
            failed,
            window,
            cx,
            move |backend| store.run(backend).transpose(),
            move |view, reply, window, cx| {
                if let Some(value) = reply {
                    done(view, value, window, cx);
                }
            },
        );
    }

    pub(super) fn take_reply(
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
        self.show_hidden_message(cx);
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
        if loads.book_list {
            self.open_book_source(cx);
            return;
        }
        self.stop_word_speech(cx);
        self.nav(cx, |s| s.go(screen));
        if loads.highlights
            && let Some(detail) = self.state.notebook.shown_detail().cloned()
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

    pub(crate) fn back_screen(&self) -> Screen {
        match self.state.back_target() {
            Screen::Library3d if self.library3d.is_none() => Screen::Library,
            target => target,
        }
    }

    pub fn back_to_library(&mut self, cx: &mut Context<Self>) {
        self.go(self.back_screen(), cx);
    }

    pub(crate) fn nav(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut ViewState)) {
        change(&mut self.state);
        self.stop_sample_of_closed_sheet(cx);
        if !self.state.screen.keeps_library_3d() && self.library3d.is_some() {
            self.leave_library_3d(cx);
        }
        self.desk.menu = None;
        // An element that leaves the screen gets no event when the pointer goes.
        self.desk.hovered_book = None;
        self.book.rating_hover = None;
    }

    pub fn toggle_menu(&mut self, menu: Menu, cx: &mut Context<Self>) {
        self.desk.toggle(menu);
        if self.desk.menu == Some(Menu::Libraries) {
            self.load_library_books(cx);
        }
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

    pub fn set_appearance(&mut self, appearance: Appearance, cx: &mut Context<Self>) {
        let tried = appearance_try(&theme::appearance(cx), &appearance);
        let accent_changed = self.state.apply_appearance(appearance);
        theme::apply(appearance, cx);
        if accent_changed {
            app_icon::show(appearance.accent, cx);
        }
        crate::shared::publish(crate::shared::Change::Appearance(appearance), cx);
        let turn = crate::shared::store_orders(cx).appearance.next();
        let appearances = crate::shared::appearance_store(cx);
        let order = turn.clone();
        let store = open_stores(cx).begin_change(Touched::default(), move |backend| {
            order
                .store(|| appearances.set(backend, appearance))
                .map_err(setting_not_saved)
        });
        self.store_setting(tried, turn, cx, store);
    }
}

impl Render for LibraryWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.keep_disk_as_typed(cx);
        self.follow_typed_details(window, cx);
        let drawn = self.book.said_drawn.take();
        let frame = self.render_frame(window, cx);
        // A frame without the page (a comic, the reader) ends the request: later, the focus would
        // go to the field when the book closes.
        self.book.focus_field = None;
        // A screen reader says a live node again each time it enters the tree.
        if drawn == Some(self.book.said_count) && self.book.said_drawn.get().is_none() {
            self.book.said = None;
        }
        frame
    }
}

impl LibraryWindow {
    fn render_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        crate::a11y::apply_zoom_to(window, cx, None, crate::LEAST_WINDOW);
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
                self.focus_book(&comic.focus_handle(cx), window);
            }
            let focus = comic.read(cx).root_focus();
            let has_focus = self.toast_over_book_has_focus(window, cx);
            comic.update(cx, |comic, _| comic.toast_has_focus = has_focus);
            let root = div().relative().size_full().child(comic);
            return self.over_book(root, &focus, t, window, top, cx);
        }
        if let Some(reader) = self.reader.clone() {
            if std::mem::take(&mut self.focus.focus_reader) {
                self.focus_book(&reader.focus_handle(cx), window);
            }
            let focus = reader.focus_handle(cx);
            let has_focus = self.toast_over_book_has_focus(window, cx);
            reader.update(cx, |reader, _| reader.toast_has_focus = has_focus);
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
            self.library3d_host.encoder = true;
            let toast = self.render_toast(t, window, cx);
            let intro = self.render_intro_over(t, window, cx);
            let quit_alert = self.render_quit_alert(t, cx);
            return with_introduction(div(), cx)
                .relative()
                .size_full()
                .on_mouse_down(MouseButton::Left, |event: &MouseDownEvent, window, _| {
                    if is_title_bar_double_click(f32::from(event.position.y), event.click_count) {
                        window.titlebar_double_click();
                    }
                })
                .child(view)
                .children(intro)
                .children(quit_alert)
                .children(toast)
                .children(top.edges(t))
                .into_any_element();
        }
        if self.state.stats.story.is_some() {
            // The slides and the alert are beside the story, not in it: the keys of the story turn
            // its cards.
            return with_introduction(div(), cx)
                .relative()
                .size_full()
                .child(self.render_story(t, window, cx))
                .children(self.render_intro_over(t, window, cx))
                .children(self.render_quit_alert(t, cx))
                .children(top.edges(t))
                .into_any_element();
        }
        self.render_desk(t, window, top, cx)
    }
}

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

struct Sheets {
    review: Option<AnyElement>,
    service_review: Option<AnyElement>,
    eject_alert: Option<AnyElement>,
    edit: Option<AnyElement>,
    many: Option<AnyElement>,
    merge: Option<AnyElement>,
    split: Option<AnyElement>,
    remove_selection: Option<AnyElement>,
    source_question: Option<AnyElement>,
    book_alert: Option<AnyElement>,
    audiobook_alert: Option<AnyElement>,
    discard: Option<AnyElement>,
    quit_alert: Option<AnyElement>,
    audiobook_voice: Option<AnyElement>,
    smart: Option<AnyElement>,
    import: Option<AnyElement>,
    covers_review: Option<AnyElement>,
    details_review: Option<AnyElement>,
    replace_found: Option<AnyElement>,
    health_sheet: Option<AnyElement>,
    add_review: Option<AnyElement>,
    intro: Option<AnyElement>,
}

impl Sheets {
    fn any_open(&self) -> bool {
        self.review.is_some()
            || self.service_review.is_some()
            || self.eject_alert.is_some()
            || self.edit.is_some()
            || self.many.is_some()
            || self.merge.is_some()
            || self.split.is_some()
            || self.remove_selection.is_some()
            || self.source_question.is_some()
            || self.book_alert.is_some()
            || self.audiobook_alert.is_some()
            || self.quit_alert.is_some()
            || self.audiobook_voice.is_some()
            || self.smart.is_some()
            || self.import.is_some()
            || self.covers_review.is_some()
            || self.details_review.is_some()
            || self.replace_found.is_some()
            || self.health_sheet.is_some()
            || self.add_review.is_some()
            || self.intro.is_some()
    }
}

impl LibraryWindow {
    fn follow_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.book.window_height = f32::from(window.viewport_size().height);
        self.focus_back_from_held(false, window, cx);
        if std::mem::take(&mut self.focus.focus_window) {
            window.focus(&self.surface_focus(cx));
        }
        // After `focus_window`: the search takes the focus in this frame, not the window.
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

    fn shows_toast_over_book(&self) -> bool {
        self.state.quit.stopping || self.shows_refusal_of_quit()
    }

    fn toast_over_book_has_focus(&self, window: &mut Window, cx: &App) -> bool {
        let has_focus = self.toast_has_focus(window, cx);
        let stays = self.shows_toast_over_book();
        if has_focus && !stays {
            self.focus_under_toast(None, window, cx);
        }
        has_focus && stays
    }

    /// In each frame the book takes the focus back from an element outside `focus`, except from a
    /// toast (`toast_has_focus`), so the slides and the alert count as a part of it.
    fn over_book(
        &mut self,
        root: Div,
        focus: &FocusHandle,
        t: &Theme,
        window: &mut Window,
        top: TopLayers,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let review = self.render_add_review(t, window, cx);
        let part_of_book = |layer: AnyElement| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .track_focus(focus)
                .child(layer)
        };
        let intro = self.render_intro_over(t, window, cx).map(part_of_book);
        let quit_alert = self.render_quit_alert(t, cx).map(part_of_book);
        let toast = (self.shows_toast_over_book())
            .then(|| self.render_toast(t, window, cx))
            .flatten();
        let edges = top.edges(t);
        with_introduction(self.on_file_drag(root, cx), cx)
            .children(review)
            .children(intro)
            .children(quit_alert)
            .children(toast)
            .child(top.drop_listeners)
            .children(top.drop)
            .children(edges)
            .into_any_element()
    }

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
            source_question: self.render_source_question(t, window, cx),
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
            replace_found: self.render_replace_found(t, cx),
            health_sheet: self.render_health_sheet(t, window, cx),
            add_review: self.render_add_review(t, window, cx),
            intro: self.render_intro(t, window, cx),
        }
    }

    fn render_desk(
        &mut self,
        t: &Theme,
        window: &mut Window,
        top: TopLayers,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.set_focus_home(window, cx);
        let rail = f32::from(window.viewport_size().width) < RAIL_BELOW;
        if !rail {
            self.desk.sidebar_open = false;
        }
        self.sources.rail = rail;
        let sidebar = if rail {
            self.render_rail(t, cx)
        } else {
            self.render_sidebar(t, window, cx)
        };
        let sidebar_over =
            (rail && self.desk.sidebar_open).then(|| self.render_sidebar_over(t, window, cx));
        let screen = self.render_place(t, window, cx);
        let names: Vec<String> = self
            .state
            .library
            .libraries
            .iter()
            .map(|l| l.name.clone())
            .collect();
        crate::menus::show_libraries(names, cx);
        let sheets = self.render_sheets(t, window, cx);
        // A change in a frame asks for no new frame.
        if self.book.edit_waiting.is_some() || self.desk.late_edit.is_some() {
            let covered = sheets.any_open();
            cx.defer_in(window, move |this, window, cx| {
                this.open_late_edits(covered, window, cx)
            });
        }
        let backdrop = self.menu_backdrop(cx);
        let library_menu = self
            .render_library_menu(t, cx)
            .or_else(|| self.render_source_menu(t, cx));
        let toast = self.render_toast_over(t, window, sheets.any_open(), cx);
        self.focus_eject_offer(sheets.any_open(), window, cx);
        self.focus_field_of_page(sheets.any_open(), window, cx);
        let body = &t.text.body;
        let root = self.on_file_drag(div(), cx);
        let reads = window.a11y_collecting();
        let root = root
            .track_focus(&self.focus.main)
            .key_context(crate::many::sheet::WINDOW_CONTEXT);
        let root = with_introduction(self.with_window_actions(root, reads, cx), cx);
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
            .children(sheets.source_question)
            .children(sheets.book_alert)
            .children(sheets.audiobook_alert)
            .children(sheets.audiobook_voice)
            .children(sheets.eject_alert)
            .children(sheets.import)
            .children(sheets.covers_review)
            .children(sheets.details_review)
            .children(sheets.replace_found)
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
            .child(self.watch_the_mouse_buttons(cx))
            .into_any_element()
    }

    fn render_place(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(why) = self.state.server.connection_unread.clone() {
            return self.render_connection_unread(t, &why, cx);
        }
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
            Screen::BookSources => self.render_book_source(t, window, cx),
        }
    }

    fn with_window_actions(&self, root: Div, reads: bool, cx: &mut Context<Self>) -> Div {
        root.on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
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
        .on_action(cx.listener(|this, _: &crate::Quit, window, cx| this.request_quit(window, cx)))
        .on_action(
            cx.listener(|this, _: &crate::input::SelectAll, _, cx| this.select_all_books(cx)),
        )
        .on_action(
            cx.listener(|this, _: &crate::many::sheet::ClearSelection, _, cx| {
                // A binding goes before the key listeners, and the introduction takes Escape in
                // its own key listener.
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
        .on_action(cx.listener(|this, _: &ReadPrivately, _, cx| this.read_privately(cx)))
        .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, _, cx| {
            if this.desk.menu.take().is_none() {
                this.desk.sidebar_open = false;
            }
            cx.notify();
        }))
        // An item of the menu bar without its action is off.
        .when(self.state.server.connection.can_add_books(), |d| {
            d.on_action(cx.listener(|this, _: &crate::menus::AddBooks, _, cx| this.add_books(cx)))
        })
        .when(self.state.is_admin(), |d| {
            d.on_action(cx.listener(|this, _: &crate::menus::ImportCalibre, _, cx| {
                this.open_import(None, cx)
            }))
        })
    }
}

fn with_introduction(root: Div, cx: &mut Context<LibraryWindow>) -> Div {
    root.on_action(
        cx.listener(|this, _: &crate::menus::ShowIntroduction, _, cx| {
            crate::intro::show_again(this, cx)
        }),
    )
}

fn with_go_actions(root: Div, cx: &mut Context<LibraryWindow>) -> Div {
    root.on_action(cx.listener(|this, _: &crate::menus::GoBack, _, cx| {
        if this.state.screen == Screen::Book {
            this.leave_book_page(cx);
        } else if this.state.screen == Screen::BookSources {
            this.back_from_source(cx);
        } else {
            this.back_to_library(cx);
        }
        cx.notify();
    }))
    .on_action(cx.listener(|this, _: &crate::menus::GoLibrary, _, cx| this.go(Screen::Library, cx)))
    .on_action(
        cx.listener(|this, _: &crate::menus::GoNotebook, window, cx| {
            this.open_place(Screen::Notebook, window, cx)
        }),
    )
    .on_action(cx.listener(|this, _: &crate::menus::GoStats, window, cx| {
        this.open_place(Screen::Stats, window, cx)
    }))
    .on_action(cx.listener(|this, _: &crate::menus::GoHealth, _, cx| this.go(Screen::Health, cx)))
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
    pub(crate) fn escape_to_library(&mut self, cx: &mut Context<Self>) -> bool {
        let place = matches!(
            self.state.screen,
            Screen::Notebook | Screen::Stats | Screen::Health | Screen::Sync
        );
        let open = self.desk.menu.is_some()
            || self.desk.sidebar_open
            || self.state.shows_sheet_over_screen()
            || self.state.sync.eject_alert
            || self.shows_window_sheet();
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

    fn close_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let in_book = self.reader.is_some() || self.comic.is_some();
        let covered = self.state.quit_alert().is_some()
            || self.state.health.review.is_some()
            || self.intro_asked();
        if in_book && covered {
            return;
        }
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
