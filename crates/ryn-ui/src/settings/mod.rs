use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext, Bounds, ClickEvent, Context, Corner, Div, ElementId, Entity,
    FocusHandle, Focusable, FontWeight, Global, KeyBinding, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, SharedString, Stateful, Task,
    TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions, actions, anchored, canvas,
    deferred, div, prelude::*, px, size,
};
use ryn_api::devices::OnDeviceConnect;
use ryn_api::{
    ApiResult, Appearance, Backend, Connection, DeviceOptions, KindleContentType, Level, LibraryId,
    ReaderSettings, ServerStatus,
};
use ryn_view::failure::{Try, already_said, not_done};
use ryn_view::open_stores::Touched;
use ryn_view::reader::place::{setting_not_saved, setting_not_saved_text};
use ryn_view::settings::actions as settings_actions;
use ryn_view::settings::devices::{MacKind, mac_kind};
use ryn_view::settings::notices::{OpenTry, Setting, Tried};
use ryn_view::settings::state::{
    self, Confirm, ConfirmCall, ConfirmRun, Confirmed, Editing, NameSave, Reload, SettingsEscape,
    SettingsList, SettingsState, SharedChange, Tab, TabLoad, TickLoad, confirm_text,
};
use ryn_view::store_order::StoreOrder;

use crate::assets::{Icon, icon};
use crate::input::{InputEvent, TextInput};
use crate::job_notice;
use crate::listen::picker::{PickerEvent, VoicePickerSheet};
use crate::shared::{self, Change};
use crate::sheet;
use crate::theme::{self, Theme};
use crate::ui::{self, Kind, Size, TextStyled, c};

pub(crate) mod accessibility;
mod appearance;
mod connection;
mod devices;
mod ereaders;
mod language;
mod libraries;
mod library3d;
mod loads;
mod notices;
mod reader_apps;
mod reading;
mod reading_services;
mod reveal;
mod service_key;
mod speak;
mod stored_fields;
mod window_size;

use loads::{after_close, after_close_always};
use stored_fields::stored_fields;
use window_size::{max_height, resize_keep_top};

pub(crate) use appearance::appearance_try;
pub(crate) use ereaders::device_options_try;
pub(crate) use library3d::library3d_try;
pub use reader_apps::ReaderAppsView;
pub(crate) use reading::reader_try;
pub use service_key::ServiceKeyFields;

actions!(readwyn_settings, [CloseSettings, Dismiss]);

pub const SETTINGS_CONTEXT: &str = "SettingsWindow";

pub const WIDTH: f32 = 880.0;
pub const CONTROLS_INSET: (f32, f32) = (20.0, 13.0);
const LABEL_COLUMN: f32 = 160.0;
pub const ONE_COLUMN_BELOW: f32 = 700.0;
/// The nine normal tabs need about 863 px for one row.
pub const TIGHT_TABS_BELOW: f32 = 870.0;
const SAMPLE_ADDRESS: &str = "192.168.1.20:7313";
/// 0.5 s to 1 s. In the frame of the change, the note would come before the name of the new choice.
const APPLIED_NOTE_TICKS: u8 = 2;

pub fn bindings() -> Vec<KeyBinding> {
    vec![
        crate::keys::binding("cmd-w", CloseSettings, Some(SETTINGS_CONTEXT)),
        crate::keys::binding("escape", Dismiss, Some(SETTINGS_CONTEXT)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
}

pub fn tab_icon(tab: Tab) -> Icon {
    match tab {
        Tab::Appearance => Icon::Appearance,
        Tab::Language => Icon::Language,
        Tab::Reading => Icon::Reading,
        Tab::Accessibility => Icon::Accessibility,
        Tab::Libraries => Icon::Library,
        Tab::Library3d => Icon::Hall,
        Tab::Ereaders => Icon::Ereader,
        Tab::Services => Icon::Sync,
        Tab::Devices => Icon::Display,
    }
}

pub fn device_icon(name: &str) -> Icon {
    match mac_kind(name) {
        MacKind::MacBook => Icon::Laptop,
        MacKind::MacMini => Icon::MacMini,
        MacKind::Display => Icon::Display,
        MacKind::Mac => Icon::Mac,
    }
}

struct SettingsHandle(WindowHandle<SettingsWindow>);

impl Global for SettingsHandle {}

pub fn open(tab: Option<Tab>, cx: &mut App) -> Option<WindowHandle<SettingsWindow>> {
    if let Some(handle) = window(cx) {
        let shown = handle.update(cx, |view, window, cx| {
            if let Some(tab) = tab {
                view.show_tab(tab, window, cx);
            }
            view.reload(cx);
            window.activate_window();
        });
        if shown.is_ok() {
            return Some(handle);
        }
    }
    let backend = shared::backend(cx)?;
    let tab = tab.unwrap_or_default();
    let handle = cx
        .open_window(window_options(tab, cx), |window, cx| {
            cx.new(|cx| SettingsWindow::new(backend, tab, window, cx))
        })
        .ok()?;
    cx.set_global(SettingsHandle(handle));
    cx.activate(true);
    Some(handle)
}

pub fn open_speak(cx: &mut App) {
    if let Some(handle) = open(Some(Tab::Reading), cx) {
        let _ = handle.update(cx, |view, _, cx| {
            view.scroll_to_end = true;
            cx.notify();
        });
    }
}

pub fn open_create_library(cx: &mut App) {
    if let Some(handle) = open(Some(Tab::Libraries), cx) {
        let _ = handle.update(cx, |view, window, cx| {
            view.edit_name(Editing::NewLibrary, "", window, cx)
        });
    }
}

pub fn window(cx: &App) -> Option<WindowHandle<SettingsWindow>> {
    let handle = cx.try_global::<SettingsHandle>()?.0;
    cx.windows()
        .iter()
        .any(|w| w.window_id() == handle.window_id())
        .then_some(handle)
}

/// Without the name of the tab: Orca says each new title, so it would say the tab twice at each
/// arrow key in the tabs.
pub fn window_title() -> &'static str {
    ryn_text::text!("settings-mod-settings")
}

pub fn window_options(tab: Tab, cx: &App) -> WindowOptions {
    let (x, y) = CONTROLS_INSET;
    let mut height = first_height(tab);
    if let Some(most) = max_height(None, cx) {
        height = height.min(most);
    }
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(WIDTH), px(height)),
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(window_title().into()),
            appears_transparent: true,
            traffic_light_position: Some(gpui::point(px(x), px(y))),
        }),
        is_resizable: false,
        window_decorations: crate::chrome::decorations(),
        app_id: crate::chrome::app_id(),
        ..Default::default()
    }
}

fn first_height(tab: Tab) -> f32 {
    match tab {
        Tab::Appearance => 580.,
        Tab::Language => 1240.,
        Tab::Reading => 1000.,
        Tab::Accessibility => 720.,
        Tab::Libraries => 500.,
        Tab::Library3d => 620.,
        Tab::Ereaders => 720.,
        Tab::Services => 300.,
        Tab::Devices => 860.,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsMenu {
    Font,
    PageTurn,
    ListenAddress,
    PairLevel,
    RequestLevel { id: String, at: ryn_api::Timestamp },
    MacLevel(String),
    Library3dTier(LibraryId),
    SpeakLanguage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slider {
    Size,
    Spacing,
    Margins,
    LookSpeed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlidBy {
    Press,
    Drag,
}

impl SlidBy {
    /// A refused value still shows, so a press at its place stores it again. A drag gives the same
    /// place many times, and it must not try a full disk each time.
    fn stores_again(self, order: &StoreOrder) -> bool {
        self == SlidBy::Press && order.last_store_failed()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RenameTarget {
    Library(LibraryId),
    Ereader(String),
    /// `Some` holds the name of a saved library: its row shows only when the list loads again.
    NewLibrary(Option<String>),
}

impl RenameTarget {
    fn of(editing: &Editing) -> RenameTarget {
        match editing {
            Editing::Library(id) => RenameTarget::Library(id.clone()),
            Editing::Ereader(key) => RenameTarget::Ereader(key.clone()),
            Editing::NewLibrary => RenameTarget::NewLibrary(None),
        }
    }
}

pub struct SettingsWindow {
    backend: Arc<dyn Backend>,
    pub tab: Tab,
    focus: FocusHandle,
    larger_text_focus: FocusHandle,
    tab_focus: FocusHandle,
    menu_focus: FocusHandle,
    radio_focus: [FocusHandle; 2],
    radio_stepped: Stepped,
    larger_stepped: Stepped,
    answer_focus: FocusHandle,
    answer_moved: bool,
    page_colour_focus: FocusHandle,
    script_font_focus: HashMap<ryn_api::Script, FocusHandle>,
    one_column: bool,
    pub state: SettingsState,
    pub menu: Option<SettingsMenu>,
    edit_input: Entity<TextInput>,
    new_library_input: Entity<TextInput>,
    address_input: Entity<TextInput>,
    port_input: Entity<TextInput>,
    code_input: Entity<TextInput>,
    code_entry_shown: bool,
    card_focus: FocusHandle,
    rename_focus: FocusHandle,
    restore_focus: FocusHandle,
    rename_target: Option<RenameTarget>,
    applied: bool,
    applied_wait: Option<u8>,
    pub opds: ReaderAppsView,
    keys: ServiceKeyFields,
    scroll: gpui::ScrollHandle,
    dictionaries_drawn: ui::Drawn,
    dragging: Option<Slider>,
    slider_bounds: Rc<RefCell<HashMap<Slider, Bounds<Pixels>>>>,
    measured: Rc<Cell<(f32, f32)>>,
    asked_height: Option<f32>,
    scroll_to_end: bool,
    toast: notices::ToastFocus,
    speak_picker: Option<(Entity<VoicePickerSheet>, gpui::Subscription)>,
    polling: bool,
    _subscriptions: Vec<gpui::Subscription>,
    _poll: Task<()>,
}

impl Focusable for SettingsWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn shared_change(change: SharedChange) -> Change {
    match change {
        SharedChange::Libraries => Change::Libraries,
        SharedChange::Ereaders => Change::Ereaders,
        SharedChange::Server => Change::Server,
        SharedChange::Services => Change::Services,
    }
}

impl SettingsWindow {
    pub fn new(
        backend: Arc<dyn Backend>,
        tab: Tab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> SettingsWindow {
        let edit_input =
            cx.new(|cx| TextInput::new(ryn_text::text!("settings-mod-name"), cx).bare());
        let new_library_input = cx.new(|cx| {
            let mut input = TextInput::new(ryn_text::text!("settings-mod-name"), cx)
                .bare()
                .a11y_label(ryn_text::text!("settings-libraries-new-name-spoken"))
                .a11y_description(ryn_text::text!("settings-libraries-new-name-hint-spoken"));
            input.set_a11y_placeholder(None);
            input
        });
        // Without a label, a screen reader says the sample address as the name of the field.
        let address_input = cx.new(|cx| {
            let mut input = TextInput::new(SAMPLE_ADDRESS, cx)
                .bare()
                .a11y_label(ryn_text::text!("settings-devices-address"));
            input.set_a11y_placeholder(Some(
                ryn_text::text!(
                    "settings-devices-address-example-spoken",
                    address = SAMPLE_ADDRESS
                )
                .into(),
            ));
            input
        });
        let port_input = cx.new(|cx| {
            TextInput::new("7313", cx)
                .bare()
                .a11y_label(ryn_text::text!("settings-devices-port"))
        });
        let code_input = cx.new(|cx| {
            let mut input = TextInput::new("", cx)
                .bare()
                .a11y_label(ryn_text::text!("settings-devices-pairing-code-spoken"));
            input.set_a11y_placeholder(Some(
                ryn_text::text!("settings-devices-pairing-code-hint-spoken").into(),
            ));
            input
        });
        let hub = shared::hub(cx);
        let mut subscriptions = vec![
            cx.subscribe(&hub, |this, _, change: &Change, cx| {
                this.on_change(change, cx)
            }),
            cx.subscribe(&edit_input, |this, _, event: &InputEvent, cx| match event {
                InputEvent::Submitted(name) => this.save_name(name.clone(), cx),
                InputEvent::Changed(_) => cx.notify(),
            }),
            cx.subscribe(
                &new_library_input,
                |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Submitted(name) => this.save_name(name.clone(), cx),
                    InputEvent::Changed(_) => cx.notify(),
                },
            ),
            cx.subscribe(
                &address_input,
                |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Submitted(_) => this.connect_to_address(cx),
                    InputEvent::Changed(_) => cx.notify(),
                },
            ),
            cx.subscribe(&port_input, |this, _, event: &InputEvent, cx| {
                if let InputEvent::Submitted(_) = event {
                    this.save_port(cx);
                }
            }),
            cx.subscribe(&code_input, |this, _, event: &InputEvent, cx| match event {
                InputEvent::Submitted(_) => this.pair_with_code(cx),
                InputEvent::Changed(_) => {
                    this.pair_with_code(cx);
                    cx.notify();
                }
            }),
        ];
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.poll_load(Self::reload, cx);
            }
        }));
        let (opds, opds_subscriptions) = ReaderAppsView::new(cx);
        subscriptions.extend(opds_subscriptions);
        let (keys, keys_subscriptions) = ServiceKeyFields::new(cx);
        subscriptions.extend(keys_subscriptions);
        let focus = cx.focus_handle();
        let tab_focus = cx.focus_handle();
        window.focus(&tab_focus);
        window.set_window_title(window_title());
        let mut view = SettingsWindow {
            backend,
            tab,
            focus,
            larger_text_focus: cx.focus_handle(),
            tab_focus,
            menu_focus: cx.focus_handle(),
            radio_focus: [cx.focus_handle(), cx.focus_handle()],
            radio_stepped: Stepped::default(),
            larger_stepped: Stepped::default(),
            answer_focus: cx.focus_handle(),
            answer_moved: false,
            page_colour_focus: cx.focus_handle(),
            script_font_focus: HashMap::new(),
            one_column: false,
            state: SettingsState::default(),
            menu: None,
            edit_input,
            new_library_input,
            address_input,
            port_input,
            code_input,
            code_entry_shown: false,
            card_focus: cx.focus_handle(),
            rename_focus: cx.focus_handle(),
            restore_focus: cx.focus_handle(),
            rename_target: None,
            applied: false,
            applied_wait: None,
            opds,
            keys,
            scroll: gpui::ScrollHandle::new(),
            dictionaries_drawn: ui::Drawn::default(),
            dragging: None,
            slider_bounds: Rc::default(),
            measured: Rc::default(),
            asked_height: None,
            scroll_to_end: false,
            toast: notices::ToastFocus::new(cx),
            speak_picker: None,
            polling: false,
            _subscriptions: subscriptions,
            _poll: Task::ready(()),
        };
        view.state.notices = shared::settings_notices(cx);
        view._poll = view.poll(cx);
        view.reload(cx);
        view
    }

    pub fn scroll_to_end(&self) {
        self.scroll.scroll_to_bottom();
    }

    pub fn drawn(&self) -> bool {
        self.measured.get().1 > 0.
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.load_connection(cx);
        self.load_tab(cx);
        self.load_server_status(cx);
    }

    fn load_connection(&mut self, cx: &mut Context<Self>) {
        self.load(
            (state::CONNECTION_LOAD, Self::load_connection),
            cx,
            settings_actions::load_connection,
            |view, connection, cx| view.connection_read(connection, cx),
        );
    }

    /// The other windows did not read it. A text that the user types there is for its computer.
    fn connection_read(&mut self, connection: Connection, cx: &mut Context<Self>) {
        if self.set_connection(connection.clone(), cx) {
            shared::publish(Change::Connection(connection), cx);
        }
    }

    /// `false`: this window shows it already.
    fn set_connection(&mut self, connection: Connection, cx: &mut Context<Self>) -> bool {
        self.state.set_load_error(state::CONNECTION_LOAD, None);
        let Some(applied) = self.state.apply_connection(connection) else {
            return false;
        };
        if let Some(address) = applied.address
            && self.address_input.read(cx).text().trim().is_empty()
        {
            self.address_input
                .update(cx, |input, cx| input.set_text(&address, cx));
        }
        self.tab = self.state.shown_tab(self.tab);
        if applied.other {
            self.state.clear_load_errors();
            self.load_tab(cx);
        }
        cx.notify();
        true
    }

    fn load_tab(&mut self, cx: &mut Context<Self>) {
        for &list in self.tab.loads() {
            self.load_list(list, cx);
        }
    }

    fn load_list(&mut self, list: TabLoad, cx: &mut Context<Self>) {
        match list {
            TabLoad::Reading => self.load_reading(cx),
            TabLoad::Libraries => self.load_libraries(cx),
            TabLoad::Library3d => self.load_library3d(cx),
            TabLoad::Ereaders => self.load_ereaders(cx),
            TabLoad::Services => self.load_services(cx),
            TabLoad::Devices => self.load_devices(cx),
            TabLoad::Language => self.load_languages(cx),
        }
    }

    fn run_reload(&mut self, reload: Reload, cx: &mut Context<Self>) {
        match reload.list {
            SettingsList::Libraries => self.load_libraries(cx),
            SettingsList::Ereaders => self.load_ereaders(cx),
            SettingsList::Services => self.load_services(cx),
            SettingsList::Devices => self.load_devices(cx),
            SettingsList::ReaderApps => self.load_reader_apps(cx),
            SettingsList::Dictionaries => self.load_dictionaries(cx),
            SettingsList::Speak => self.load_speak(cx),
            SettingsList::Materials => self.load_materials(cx),
            SettingsList::Languages => self.load_languages(cx),
        }
        if let Some(change) = reload.publish {
            shared::publish(shared_change(change), cx);
        }
    }

    fn reload_list(&mut self, list: TabLoad, cx: &mut Context<Self>) {
        if self.tab.reloads(list) {
            self.load_list(list, cx);
        }
    }

    fn load_library3d(&mut self, cx: &mut Context<Self>) {
        self.load_choices(
            ("library3d", Self::load_library3d),
            |orders| vec![&orders.library3d],
            cx,
            settings_actions::load_library3d,
            |view, settings, _| view.state.apply_library3d(settings),
        );
        self.load_materials(cx);
    }

    pub(super) fn load_materials(&mut self, cx: &mut Context<Self>) {
        self.load(
            ("materials", Self::load_materials),
            cx,
            settings_actions::load_materials,
            |view, materials, _| view.state.apply_materials(materials),
        );
    }

    fn load_reading(&mut self, cx: &mut Context<Self>) {
        self.load_choices(
            ("reading", Self::load_reading),
            |orders| vec![&orders.reader],
            cx,
            settings_actions::load_reading,
            |view, settings, _| view.state.apply_reading(settings),
        );
        self.load_dictionaries(cx);
        self.load_speak(cx);
    }

    fn load_dictionaries(&mut self, cx: &mut Context<Self>) {
        self.load_choices(
            ("dictionaries", Self::load_dictionaries),
            |orders| vec![&orders.dictionaries],
            cx,
            settings_actions::load_dictionaries,
            |view, dictionaries, _| view.state.apply_dictionaries(dictionaries),
        );
    }

    pub(super) fn load_services(&mut self, cx: &mut Context<Self>) {
        self.load(
            ("services", Self::load_services),
            cx,
            settings_actions::load_services,
            |view, services, _| view.state.apply_services(services),
        );
    }

    fn load_jobs(&mut self, cx: &mut Context<Self>) {
        self.load(
            ("jobs", Self::load_jobs),
            cx,
            settings_actions::load_jobs,
            |view, jobs, cx| {
                if jobs.is_some_and(|jobs| view.state.apply_jobs(jobs)) {
                    view.load_libraries(cx);
                    shared::publish(Change::Libraries, cx);
                }
            },
        );
    }

    fn load_ereaders(&mut self, cx: &mut Context<Self>) {
        self.load_ereader_options(cx);
        // A request makes the reply of the load that runs stale.
        let asked = (!self.state.load_runs("ereaders")).then(|| self.state.ereaders_request());
        self.load(
            ("ereaders", Self::load_ereaders),
            cx,
            |backend| Ok(settings_actions::load_ereaders(backend)),
            move |view, reply, _| {
                if let Some(asked) = asked {
                    view.state.apply_ereaders(&asked, reply);
                }
            },
        );
    }

    pub(super) fn load_ereader_options(&mut self, cx: &mut Context<Self>) {
        self.load_choices(
            ("ereader-options", Self::load_ereader_options),
            |orders| vec![&orders.device_options.defaults, &orders.on_connect],
            cx,
            settings_actions::load_ereader_options,
            |view, reply, _| view.state.apply_ereader_options(reply),
        );
    }

    fn load_devices(&mut self, cx: &mut Context<Self>) {
        self.load_reader_apps(cx);
        self.load(
            (state::DEVICES_LOAD, Self::load_devices),
            cx,
            |backend| Ok(settings_actions::load_devices(backend)),
            |view, reply, cx| {
                let applied = view.state.apply_devices(reply);
                view.close_menu_of_gone_row();
                if let Some(port) = applied.port {
                    let port = port.to_string();
                    view.port_input
                        .update(cx, |input, cx| input.set_text(&port, cx));
                }
                if let Some(connection) = applied.connection {
                    view.connection_read(connection, cx);
                }
            },
        );
    }

    fn load_server_status(&mut self, cx: &mut Context<Self>) {
        if !self.state.needs_server_status(self.tab) {
            return;
        }
        self.load(
            ("server-status", Self::load_server_status),
            cx,
            |backend| Ok(settings_actions::load_server_status(backend)),
            |view, status, _| view.state.apply_server_status(view.tab, status),
        );
    }

    fn poll(&self, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                if this.update(cx, |view, cx| view.tick(cx)).is_err() {
                    break;
                }
            }
        })
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        if let Some(ticks) = self.applied_wait {
            if self.state.message.is_some() {
                self.applied_wait = None;
            } else if ticks + 1 >= APPLIED_NOTE_TICKS {
                self.applied_wait = None;
                self.applied = true;
                cx.notify();
            } else {
                self.applied_wait = Some(ticks + 1);
            }
        }
        let load = self.state.tick(self.tab);
        if self.state.ticks.is_multiple_of(4)
            && cx.default_global::<crate::presence::Presence>().is_shown()
        {
            self.poll_load(Self::load_server_status, cx);
        }
        let load = match load {
            TickLoad::Dictionaries => Self::load_dictionaries,
            TickLoad::Materials => Self::load_materials,
            TickLoad::LibrariesVersion => Self::check_libraries,
            TickLoad::Speak => Self::load_speak,
            TickLoad::Jobs => Self::load_jobs,
            TickLoad::Devices => Self::load_devices,
            TickLoad::Language => Self::load_languages,
            TickLoad::Nothing => return,
        };
        self.poll_load(load, cx);
    }

    fn on_change(&mut self, change: &Change, cx: &mut Context<Self>) {
        match change {
            Change::Appearance(_) | Change::CurrentLibrary(_) => cx.notify(),
            Change::Libraries => self.reload_list(TabLoad::Libraries, cx),
            Change::Services => self.reload_list(TabLoad::Services, cx),
            Change::ServiceKey(service) => {
                self.state.apply_service_key_changed(service);
                self.reload_list(TabLoad::Services, cx);
            }
            Change::Connection(connection) => {
                self.set_connection(connection.clone(), cx);
            }
            Change::Reader(settings) => {
                self.state.apply_reading(*settings);
                cx.notify();
            }
            Change::Ereaders | Change::EreaderOptions => self.reload_list(TabLoad::Ereaders, cx),
            Change::DefaultOptions(options) => {
                self.state.show_default_options(*options);
                cx.notify();
            }
            Change::Devices(devices) => {
                self.state.apply_detected_devices(devices.clone());
                cx.notify();
            }
            Change::VoiceOfSettingsNotStored(tried, why) => {
                let tried = self.begin_try(tried.clone());
                self.refused(&tried, why);
                cx.notify();
            }
            Change::HighlightDeleted(_)
            | Change::HighlightStoredAfterClose(_)
            | Change::HighlightNotStored(_)
            | Change::BookmarkNotStored(_)
            | Change::WordNotStored(_)
            | Change::SettingNotStored(_)
            | Change::PlaceNotStored(_)
            | Change::HighlightUndone { .. } => {}
            Change::Server => {
                self.reload_list(TabLoad::Devices, cx);
                self.load_server_status(cx);
            }
            Change::ImportCalibre | Change::OpenLibrary(_) | Change::NoteNotStored(_) => {}
            Change::Languages if self.tab == Tab::Language => self.load_languages(cx),
            Change::Languages => {}
            Change::Library3d(settings) => {
                self.state.apply_library3d(settings.clone());
                cx.notify();
            }
        }
    }

    pub fn show_tab(&mut self, tab: Tab, _window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.state.show_tab(self.tab, tab) {
            self.tab = tab;
            self.menu = None;
            self.scroll_to_end = false;
            self.scroll.set_offset(gpui::point(px(0.), px(0.)));
            self.load_tab(cx);
        }
        cx.notify();
    }

    pub(super) fn note_applied(&mut self) {
        if !self.applied && self.applied_wait.is_none() {
            self.applied_wait = Some(0);
        }
    }

    fn applied_note(&self) -> Option<Stateful<Div>> {
        self.applied.then(|| {
            div().id("settings-applied-note").a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(ryn_text::text!("settings-mod-changes-apply-spoken"))
                    .live(gpui::Live::Polite),
            )
        })
    }

    fn answer_note(&self) -> Option<Stateful<Div>> {
        self.state.answer_spoken().map(|words| {
            div().id("settings-answer-note").a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words)
                    .live(gpui::Live::Polite),
            )
        })
    }

    fn retry_note(&self) -> Option<Stateful<Div>> {
        self.state.retry_spoken().map(|words| {
            div().id("settings-retry-note").a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words)
                    .live(gpui::Live::Polite),
            )
        })
    }

    fn scroll_key(&mut self, event: &gpui::KeyDownEvent, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let offset = self.scroll.offset();
        let most = f32::from(self.scroll.max_offset().height);
        let page = (f32::from(self.scroll.bounds().size.height) - 40.).max(40.);
        let y = f32::from(offset.y);
        let y = match event.keystroke.key.as_str() {
            "pageup" => y + page,
            "pagedown" => y - page,
            "home" => 0.,
            "end" => -most,
            _ => return,
        };
        self.scroll_to_end = false;
        self.scroll
            .set_offset(gpui::point(offset.x, px(y.clamp(-most, 0.))));
        cx.stop_propagation();
        cx.notify();
    }

    pub fn toggle_menu(&mut self, menu: SettingsMenu, cx: &mut Context<Self>) {
        self.menu = if self.menu.as_ref() == Some(&menu) {
            None
        } else {
            Some(menu)
        };
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn close_menu_of_gone_row(&mut self) {
        let shown = match &self.menu {
            Some(SettingsMenu::RequestLevel { id, at }) => {
                let mut requests = self.state.macs.requests.iter();
                requests.any(|r| r.id == *id && r.at == *at)
            }
            Some(SettingsMenu::MacLevel(id)) => {
                self.state.macs.macs.iter().any(|mac| mac.id == *id)
            }
            Some(SettingsMenu::Library3dTier(id)) => {
                self.state.libraries.iter().any(|l| l.id == *id)
            }
            _ => true,
        };
        if !shown {
            self.menu = None;
        }
    }

    fn dismiss(&mut self, close_window: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.is_none()
            && self.state.confirm.is_none()
            && !self.state.backups.asking()
            && let Some((sheet, _)) = &self.speak_picker
        {
            sheet.update(cx, |sheet, cx| sheet.escape(cx));
            return;
        }
        match self
            .state
            .escape_target(self.menu.is_some(), &self.opds.state)
        {
            SettingsEscape::Menu => {
                self.menu = None;
                cx.notify();
            }
            SettingsEscape::Confirm => {
                self.state.confirm = None;
                cx.notify();
            }
            SettingsEscape::Restore => self.cancel_restore(window, cx),
            SettingsEscape::Editing => {
                self.state.editing = None;
                cx.notify();
            }
            SettingsEscape::Pairing => {
                self.close_pairing(cx);
                cx.notify();
            }
            SettingsEscape::ReaderAppSheet => {
                self.close_reader_app_sheet(cx);
                cx.notify();
            }
            SettingsEscape::ServiceKeySheet => self.close_service_key(cx),
            SettingsEscape::Nothing => {
                if close_window {
                    window.remove_window();
                }
            }
        }
    }

    pub(super) fn edit_buttons(&self, t: &Theme, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let can = self.can_save_name(cx);
        [
            small_button(
                "edit-save",
                Kind::Primary,
                ryn_text::text!("settings-mod-save"),
            )
            .disabled(!can)
            .build(t)
            .when(can, |b| {
                b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    let name = this.edited_name(cx);
                    this.save_name(name, cx)
                }))
            })
            .into_any_element(),
            small_button(
                "edit-cancel",
                Kind::Ghost,
                ryn_text::text!("settings-mod-cancel"),
            )
            .build(t)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.state.editing = None;
                cx.notify();
            }))
            .into_any_element(),
        ]
    }

    pub fn ask(&mut self, confirm: Confirm, cx: &mut Context<Self>) {
        self.menu = None;
        self.state.confirm = Some(confirm);
        cx.notify();
    }

    pub fn edit_name(
        &mut self,
        editing: Editing,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.rename_target = Some(RenameTarget::of(&editing));
        let input = self.name_input(&editing).clone();
        self.state.editing = Some(editing);
        input.update(cx, |input, cx| input.set_text(name, cx));
        window.focus(&input.focus_handle(cx));
        cx.notify();
    }

    fn name_input(&self, editing: &Editing) -> &Entity<TextInput> {
        match editing {
            Editing::NewLibrary => &self.new_library_input,
            Editing::Library(_) | Editing::Ereader(_) => &self.edit_input,
        }
    }

    fn edited_input(&self) -> &Entity<TextInput> {
        match &self.state.editing {
            Some(editing) => self.name_input(editing),
            None => &self.edit_input,
        }
    }

    pub fn can_save_name(&self, cx: &App) -> bool {
        self.state.name_free(&self.edited_name(cx))
    }

    pub fn save_name(&mut self, name: String, cx: &mut Context<Self>) {
        let request = match self.state.begin_save_name(&name) {
            NameSave::Nothing => return,
            NameSave::Closed => {
                cx.notify();
                return;
            }
            NameSave::Save(request) => request,
        };
        if request.editing == Editing::NewLibrary {
            self.rename_target = Some(RenameTarget::NewLibrary(Some(request.name.clone())));
        }
        self.state.show_saved_name(&request);
        let list = match request.editing {
            Editing::Ereader(_) => SettingsList::Ereaders,
            Editing::Library(_) | Editing::NewLibrary => SettingsList::Libraries,
        };
        let tried = self.begin_try(match &request.editing {
            Editing::NewLibrary => Setting::NewLibrary(&request.name),
            editing => Setting::Name(editing),
        });
        let closed = tried.clone();
        let store = settings_actions::begin_save_name(&shared::open_stores(cx), request);
        self.store_before_quit(
            cx,
            store,
            move |view, saved, cx| match saved.flatten() {
                Ok(saved) => {
                    tried.saved();
                    view.run_reload(saved.reload(), cx)
                }
                Err(error) => {
                    view.refused(&tried, &error.message);
                    view.run_reload(
                        Reload {
                            list,
                            publish: None,
                        },
                        cx,
                    );
                }
            },
            move |reply| {
                after_close(&closed, already_said, reply.flatten(), |saved| {
                    saved.reload().publish.map(shared_change)
                })
            },
        );
        cx.notify();
    }

    fn edited_name(&self, cx: &App) -> String {
        self.edited_input().read(cx).text()
    }

    fn confirmed(&mut self, cx: &mut Context<Self>) {
        let Some(run) = self.state.begin_confirmed() else {
            return;
        };
        match run {
            ConfirmRun::Disconnect => self.use_this_mac(cx),
            ConfirmRun::ForgetServer(id) => self.forget_server(id, cx),
            ConfirmRun::Call(call) => self.run_confirmed(call, cx),
        }
        cx.notify();
    }

    fn run_confirmed(&mut self, call: ConfirmCall, cx: &mut Context<Self>) {
        let tried = Setting::Confirmed(&call).at(&self.state.connection);
        let store = settings_actions::begin_confirmed(&shared::open_stores(cx), call);
        self.run_store(
            tried,
            store,
            cx,
            |view, done: Confirmed, cx| view.run_reload(done.reload(), cx),
            |done| done.reload().publish.map(shared_change),
        );
    }

    fn render_toolbar(
        &self,
        t: &Theme,
        tabs: &[Tab],
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let tight = f32::from(window.viewport_size().width) < TIGHT_TABS_BELOW;
        let waiting = self.state.devices_waiting();
        let mut row = div()
            .a11y(gpui::A11y::labeled(
                gpui::Role::TabList,
                ryn_text::text!("settings-mod-settings"),
            ))
            .flex()
            .justify_center()
            .flex_wrap()
            .gap(px(if tight { 0. } else { 4. }))
            .on_key_down(cx.listener({
                let tabs = tabs.to_vec();
                move |this, event: &KeyDownEvent, window, cx| {
                    let Some(now) = tabs.iter().position(|t| *t == this.tab) else {
                        return;
                    };
                    let Some(next) = ui::choice_move(event, now, tabs.len()) else {
                        return;
                    };
                    this.show_tab(tabs[next], window, cx);
                    window.focus(&this.tab_focus);
                    cx.stop_propagation();
                }
            }));
        for (index, tab) in tabs.iter().copied().enumerate() {
            let on = tab == self.tab;
            let (ink, glyph) = if on {
                (colors.accent_ink, colors.accent_ink)
            } else {
                (colors.ink_2, colors.icon)
            };
            let hover = colors.hover;
            let ink_hover = colors.ink;
            let mut a11y = gpui::A11y::labeled(gpui::Role::Tab, tab.label())
                .selected(on)
                .position(index + 1, tabs.len());
            if let Some(holds) = tab.spoken() {
                a11y = a11y.description(holds);
            }
            let mut button = div()
                // The tab, not its place: when a tab goes away, the others keep their nodes and the
                // focus.
                .id(("settings-tab", tab as usize))
                .a11y(a11y)
                .debug_selector(move || format!("settings-tab-{}", tab.label()))
                .relative()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(3.))
                .min_w(px(if tight { 0. } else { 80. }))
                .pt(px(7.))
                .px(px(if tight { 6. } else { 10. }))
                .pb(px(6.))
                .rounded(px(9.))
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight(if on { 600. } else { 500. }))
                .text_color(c(ink))
                .cursor_pointer()
                .child(icon(tab_icon(tab), 20., c(glyph)))
                .child(div().a11y_hidden().child(tab.label()));
            if on {
                button = button.bg(c(colors.accent_wash));
            } else {
                button = button.hover(move |s| s.bg(c(hover)).text_color(c(ink_hover)));
            }
            if tab == Tab::Devices && waiting {
                button = button.child(
                    div()
                        .debug_selector(|| "settings-tab-waiting".into())
                        .absolute()
                        .top(px(7.))
                        .left(gpui::relative(0.5))
                        .ml(px(10.))
                        .size(px(8.))
                        .rounded_full()
                        .bg(c(colors.accent)),
                );
            }
            button = if on {
                button.track_focus(&self.tab_focus)
            } else {
                button.no_tab()
            };
            row = row.child(crate::chrome::claim(button.on_click(cx.listener(
                move |this, _: &ClickEvent, window, cx| this.show_tab(tab, window, cx),
            ))));
        }
        let measured = self.measured.clone();
        let chrome = crate::chrome::Chrome::of(window, cx);
        let set = if chrome.windows {
            crate::chrome::Set::CloseOnly
        } else {
            crate::chrome::Set::All
        };
        let controls = crate::chrome::controls(t, chrome, set).map(|d| {
            if chrome.windows {
                d.absolute().right(px(-16.)).top_0()
            } else {
                d.absolute().right_0().top(px(8.))
            }
        });
        crate::chrome::drag_area(div())
            .relative()
            .flex_none()
            .bg(c(colors.side))
            .border_b_1()
            .border_color(c(colors.line))
            .px(px(16.))
            .pb(px(10.))
            .child(
                div()
                    .relative()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_weight(FontWeight(600.))
                    .child(div().a11y_hidden().child(self.tab.label()))
                    .children(controls),
            )
            .child(row)
            .child(
                canvas(
                    move |bounds, window, _| {
                        let height = f32::from(bounds.size.height);
                        let (old, form) = measured.get();
                        if (old - height).abs() > 0.5 {
                            measured.set((height, form));
                            // A refresh during the draw does nothing.
                            window.on_next_frame(|window, _| window.refresh());
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }

    fn render_form(&mut self, t: &Theme, window: &mut Window, cx: &mut Context<Self>) -> Div {
        self.one_column = one_column(window);
        let rows = match self.tab {
            Tab::Appearance => self.render_appearance(t, cx),
            Tab::Language => self.render_language(t, cx),
            Tab::Reading => self.render_reading(t, window, cx),
            Tab::Accessibility => self.render_accessibility(t, cx),
            Tab::Libraries => self.render_libraries(t, window, cx),
            Tab::Library3d => self.render_library3d(t, cx),
            Tab::Ereaders => self.render_ereaders(t, window, cx),
            Tab::Services => self.render_services(t, cx),
            Tab::Devices => self.render_devices(t, window, cx),
        };
        let measured = self.measured.clone();
        let one = rows.one_column;
        div()
            .relative()
            .flex()
            .flex_col()
            .pt(px(if one { 16. } else { 24. }))
            .px(px(if one { 20. } else { 40. }))
            .pb(px(if one { 24. } else { 28. }))
            .children(rows.rows)
            .children(rows.foot)
            .children(self.state.error().map(|message| {
                ui::sm(t)
                    .id("settings-error")
                    .a11y(
                        gpui::A11y::new(gpui::Role::Alert)
                            .label(message.to_owned())
                            .live(gpui::Live::Assertive),
                    )
                    .pt(px(8.))
                    .text_color(c(t.colors.negative))
                    .child(div().a11y_hidden().child(message.to_owned()))
            }))
            .child(
                canvas(
                    move |bounds, window, _| {
                        let height = f32::from(bounds.size.height);
                        let (toolbar, old) = measured.get();
                        if (old - height).abs() > 0.5 {
                            measured.set((toolbar, height));
                            window.on_next_frame(|window, _| window.refresh());
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }

    fn fit_height(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (toolbar, form) = self.measured.get();
        if toolbar <= 0. || form <= 0. {
            return;
        }
        let mut wanted = (toolbar + form).ceil();
        if self.state.pairing.is_some()
            || self.opds.state.sheet.is_some()
            || self.state.service_key.sheet.is_some()
        {
            wanted = wanted.max(600.);
        }
        if self.speak_picker.is_some() {
            wanted = wanted.max(860.);
        }
        if let Some(most) = max_height(Some(window), cx) {
            wanted = wanted.min(most);
        }
        let now = f32::from(window.viewport_size().height);
        if (wanted - now).abs() < 1. || self.asked_height == Some(wanted) {
            return;
        }
        self.asked_height = Some(wanted);
        resize_keep_top(window, wanted, cx);
    }

    fn menu_backdrop(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.menu.as_ref()?;
        Some(
            deferred(
                div()
                    .id("settings-menu-backdrop")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _: &MouseDownEvent, _, cx| this.close_menu(cx)),
                    ),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }

    fn render_confirm(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let confirm = self.state.confirm.as_ref()?;
        let (title, text, action) =
            confirm_text(confirm, &self.state.connection, &self.state.offline);
        let go = sheet::alert_button(t, "confirm-go", Kind::Danger, action)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.confirmed(cx)));
        let cancel = sheet::alert_button(
            t,
            "confirm-cancel",
            Kind::Normal,
            ryn_text::text!("settings-mod-cancel"),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.state.confirm = None;
            cx.notify();
        }));
        Some(
            sheet::alert(
                t,
                sheet::AlertText {
                    scrim: "settings-confirm-scrim",
                    id: "settings-confirm",
                    title: &title,
                    text: &text,
                    buttons: vec![go.into_any_element(), cancel.into_any_element()],
                },
            )
            .into_any_element(),
        )
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base = size(px(WIDTH), window.viewport_size().height);
        crate::a11y::apply_zoom_to(window, cx, Some(base), size(px(WIDTH), px(400.)));
        let t = theme::active(cx);
        self.follow_toast(window, cx);
        let tabs = state::tabs(&self.state.connection);
        self.tab = self.state.shown_tab(self.tab);
        if !self.radio_focus[0].is_focused(window) {
            self.radio_stepped.clear();
        }
        if !self.larger_text_focus.is_focused(window) {
            self.larger_stepped.clear();
        }
        let toolbar = self.render_toolbar(t, &tabs, window, cx);
        let edges = crate::chrome::edges(t, crate::chrome::Chrome::of(window, cx), false);
        let form = self.render_form(t, window, cx);
        let backdrop = self.menu_backdrop(cx);
        let confirm = self.render_confirm(t, cx);
        let restore = self.render_restore_alert(t, window, cx);
        let pairing = self.render_pairing(t, cx);
        let reader_app_sheet = self.render_reader_app_sheet(t, window, cx);
        let service_key_sheet = self.render_service_key_sheet(t, window, cx);
        let speak_picker = self.speak_picker.as_ref().map(|(sheet, _)| {
            sheet.update(cx, |sheet, _| sheet.theme = t);
            sheet.clone()
        });
        let over_sheet = confirm.is_some()
            || restore.is_some()
            || pairing.is_some()
            || reader_app_sheet.is_some()
            || service_key_sheet.is_some()
            || speak_picker.is_some();
        let toast = self.render_toast(t, over_sheet, window, cx);
        // The hold of the end would undo this scroll in each frame, and the control that Tab or a
        // screen reader reached would stay out of sight.
        if window.revealing() {
            self.scroll_to_end = false;
        }
        // The rows of Speak load after the first frame: hold the end until they are drawn.
        if self.scroll_to_end && self.drawn() {
            self.scroll.scroll_to_bottom();
            if !self.state.load_runs("speak") {
                self.scroll_to_end = false;
                let end = self.scroll.clone();
                window.on_next_frame(move |_, _| end.scroll_to_bottom());
            }
            cx.notify();
        }
        self.fit_height(window, cx);
        if self.rename_target.is_some() && self.state.editing.is_none() {
            let field = self.edit_input.focus_handle(cx);
            let new_field = self.new_library_input.focus_handle(cx);
            window.set_focus_home(&self.rename_focus, &[&self.focus, &field, &new_field]);
        }
        let applied_note = self.applied_note();
        let answer_note = self.answer_note();
        let retry_note = self.retry_note();
        let body = &t.text.body;
        div()
            .id("settings-window")
            .key_context(SETTINGS_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &CloseSettings, window, _| window.remove_window()))
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| this.dismiss(true, window, cx)))
            .on_action(cx.listener(|this, _: &crate::ui::CloseMenu, window, cx| {
                this.dismiss(false, window, cx)
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if let Some(slider) = this.dragging {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.slide(slider, f32::from(event.position.x), SlidBy::Drag, cx);
                    } else {
                        this.dragging = None;
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| this.dragging = None),
            )
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(c(t.colors.win))
            .text_color(c(t.colors.ink))
            .font_family(body.family)
            .text_size(px(13.5))
            .line_height(px(20.))
            .font_weight(FontWeight(body.weight))
            .child(toolbar)
            .child(
                div()
                    .id("settings-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .on_scroll_wheel(cx.listener(|this, _: &gpui::ScrollWheelEvent, _, _| {
                        this.scroll_to_end = false;
                    }))
                    .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                        this.scroll_key(event, cx)
                    }))
                    .child(form),
            )
            .children(applied_note)
            .children(answer_note)
            .children(retry_note)
            .children(backdrop)
            .children(pairing)
            .children(reader_app_sheet)
            .children(service_key_sheet)
            .children(speak_picker)
            .children(confirm)
            .children(restore)
            .children(toast)
            .children(edges)
    }
}

pub(super) struct Rows {
    rows: Vec<AnyElement>,
    foot: Option<AnyElement>,
    one_column: bool,
}

impl Rows {
    fn new(one_column: bool) -> Rows {
        Rows {
            rows: Vec::new(),
            foot: None,
            one_column,
        }
    }

    fn add(&mut self, t: &Theme, label: &str, small: Option<String>, body: impl IntoElement) {
        self.add_as(t, Some(gpui::Role::Group), label, small, None, false, body);
    }

    fn add_described(&mut self, t: &Theme, label: &str, spoken: String, body: impl IntoElement) {
        self.add_as(
            t,
            Some(gpui::Role::Group),
            label,
            None,
            Some(spoken),
            false,
            body,
        );
    }

    /// For a body that is one control with the name of the row: no group, so the name is said once.
    fn add_control(
        &mut self,
        t: &Theme,
        label: &str,
        small: Option<String>,
        body: impl IntoElement,
    ) {
        self.add_as(t, None, label, small, None, false, body);
    }

    fn add_choice(
        &mut self,
        t: &Theme,
        label: &str,
        small: Option<String>,
        body: impl IntoElement,
    ) {
        self.add_as(
            t,
            Some(gpui::Role::RadioGroup),
            label,
            small,
            None,
            false,
            body,
        );
    }

    /// `small` is not read: the first control of the body must say it as a sentence.
    fn add_noted(&mut self, t: &Theme, label: &str, small: String, body: impl IntoElement) {
        self.add_as(
            t,
            Some(gpui::Role::Group),
            label,
            Some(small),
            None,
            true,
            body,
        );
    }

    /// Orca says no description of a group: a text that the reader must hear is also on the first
    /// control of the row.
    #[allow(clippy::too_many_arguments)]
    fn add_as(
        &mut self,
        t: &Theme,
        role: Option<gpui::Role>,
        label: &str,
        small: Option<String>,
        spoken: Option<String>,
        hide_small: bool,
        body: impl IntoElement,
    ) {
        let description = spoken.or_else(|| small.clone());
        let a11y = role.map(|role| {
            let a11y = gpui::A11y::labeled(role, label.to_owned());
            match description {
                Some(description) => a11y.description(description),
                None => a11y,
            }
        });
        let first = self.rows.is_empty();
        let one = self.one_column;
        let label = div()
            .flex_none()
            .when(!one, |d| d.w(px(LABEL_COLUMN)).pt(px(6.)).text_right())
            .font_weight(FontWeight(500.))
            .child(label.to_owned())
            .children(small.map(|small| {
                div()
                    .mt(px(2.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(FontWeight(400.))
                    .text_color(c(t.colors.ink_2))
                    .when(hide_small, |d| d.a11y_hidden())
                    .child(small)
            }));
        let mut row = div()
            .when_some(a11y, |d, a11y| d.a11y(a11y))
            .flex()
            .when(one, |d| d.flex_col().gap(px(8.)).py(px(12.)))
            .when(!one, |d| d.items_start().gap(px(24.)).py(px(16.)))
            .child(label)
            .child(div().when(!one, |d| d.flex_1()).min_w_0().child(body));
        if !first {
            row = row.border_t_1().border_color(c(t.colors.line));
        }
        self.rows.push(row.into_any_element());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Check(bool),
    Radio {
        on: bool,
        index: usize,
        count: usize,
    },
}

pub(super) fn option_row(
    t: &Theme,
    id: impl Into<ElementId>,
    mark: Mark,
    title: impl Into<SharedString>,
    sub: Option<String>,
) -> Stateful<Div> {
    let spoken = sub.clone();
    option_row_described(t, id, mark, title, sub, spoken)
}

pub(super) fn option_row_described(
    t: &Theme,
    id: impl Into<ElementId>,
    mark: Mark,
    title: impl Into<SharedString>,
    sub: Option<String>,
    spoken: Option<String>,
) -> Stateful<Div> {
    let title = title.into();
    let (drawn, a11y) = match mark {
        Mark::Check(on) => {
            let a11y = gpui::A11y::labeled(gpui::Role::CheckBox, title.clone()).toggled(on);
            (
                check_mark(t, on),
                match spoken {
                    Some(spoken) => a11y.description(spoken),
                    None => a11y,
                },
            )
        }
        Mark::Radio { on, index, count } => (
            ui::radio(t, on),
            gpui::A11y::labeled(gpui::Role::RadioButton, title.clone())
                .toggled(on)
                .position(index + 1, count)
                .description(radio_place(index, count, spoken.as_deref())),
        ),
    };
    sheet::option_shell(id)
        .a11y(a11y)
        .child(drawn.a11y_hidden())
        .child(
            div()
                .a11y_hidden()
                .flex()
                .flex_col()
                .min_w_0()
                .child(title)
                .children(sub.map(|sub| ui::sm(t).child(sub))),
        )
}

pub(super) fn radio_item(item: Stateful<Div>, on: bool, focus: &FocusHandle) -> Stateful<Div> {
    ui::roving(item, on, focus)
}

/// Orca says the place of a radio button only for Where Am I, so the description says it.
pub(crate) fn radio_place(index: usize, count: usize, more: Option<&str>) -> String {
    match more {
        Some(more) => ryn_text::text!(
            "settings-choice-place-more-spoken",
            index = index + 1,
            count = count,
            more = more
        ),
        None => ryn_text::text!(
            "settings-choice-place-spoken",
            index = index + 1,
            count = count
        ),
    }
}

/// The items that an arrow key chose: they say no hint. If all items lost the hint at once, Orca
/// would say the changed description of the item that the focus left.
#[derive(Debug, Default)]
pub(super) struct Stepped(Vec<usize>);

impl Stepped {
    pub(super) fn step(&mut self, from: usize, to: usize) {
        if from != to && !self.0.contains(&to) {
            self.0.push(to);
        }
    }

    pub(super) fn hints(&self, index: usize) -> bool {
        !self.0.contains(&index)
    }

    fn clear(&mut self) {
        self.0.clear();
    }
}

pub(super) fn spoken_button(button: Stateful<Div>, name: String, disabled: bool) -> Stateful<Div> {
    button.a11y(gpui::A11y::labeled(gpui::Role::Button, name).disabled(disabled))
}

pub(super) fn spoken_button_described(
    button: Stateful<Div>,
    name: String,
    row: String,
    disabled: bool,
) -> Stateful<Div> {
    button.a11y(
        gpui::A11y::labeled(gpui::Role::Button, name)
            .description(row)
            .disabled(disabled),
    )
}

pub(super) fn menu_button(button: Stateful<Div>, name: String, open: bool) -> Stateful<Div> {
    button.a11y(
        gpui::A11y::labeled(gpui::Role::Button, name)
            .description(ryn_text::text!("settings-menu-button"))
            .expanded(open),
    )
}

pub(super) fn sentences(first: &str, second: &str) -> String {
    ryn_text::text!("settings-sentences-spoken", first = first, second = second)
}

pub(super) fn menu_choice(
    item: Stateful<Div>,
    spoken: impl Into<SharedString>,
    more: Option<&str>,
    chosen: bool,
    focus: &FocusHandle,
) -> Stateful<Div> {
    let mut a11y = gpui::A11y::labeled(gpui::Role::MenuItemRadio, spoken).toggled(chosen);
    if let Some(more) = more {
        a11y = a11y.description(more.to_owned());
    }
    let item = item.a11y(a11y);
    if chosen {
        item.track_focus(focus)
    } else {
        item
    }
}

pub(super) fn chosen_item(item: Stateful<Div>, chosen: bool, focus: &FocusHandle) -> Stateful<Div> {
    if chosen {
        item.track_focus(focus)
    } else {
        item
    }
}

pub(super) fn check_mark(t: &Theme, on: bool) -> Div {
    div().pt(px(2.)).child(ui::check(
        t,
        if on { ui::Check::On } else { ui::Check::Off },
    ))
}

pub(super) use crate::ui::{list, list_row, row_text, small_button};

pub(super) fn tile(fill: crate::theme::Rgba, ink: crate::theme::Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(7.))
        .bg(c(fill))
        .text_color(c(ink))
        .text_size(px(11.))
        .font_weight(FontWeight(700.))
}

/// The drawn value is hidden: the caller says it in the name ([`menu_button`]).
pub(super) fn select(
    t: &Theme,
    id: impl Into<ElementId>,
    text: String,
    open: bool,
) -> Stateful<Div> {
    ui::inp(t, false, open)
        .id(id)
        .cursor_pointer()
        .child(
            div()
                .a11y_hidden()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .child(text),
        )
        .child(icon(Icon::Caret, 12., c(t.colors.icon)))
}

pub(super) fn field(t: &Theme, input: &Entity<TextInput>, window: &Window, cx: &App) -> Div {
    let focused = input.focus_handle(cx).is_focused(window);
    ui::inp(t, false, focused).child(div().flex_1().min_w_0().child(input.clone()))
}

pub(super) fn anchor(button: impl IntoElement, menu: Option<AnyElement>, top: f32) -> Div {
    let mut wrapper = div().relative().flex_none().child(button);
    if let Some(menu) = menu {
        wrapper = wrapper.child(
            div().absolute().top(px(top)).left_0().size_0().child(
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

pub(super) fn live_line(t: &Theme, text: impl Into<SharedString>) -> Div {
    live_line_as(t, text, None, 1, LIVE_DOT)
}

pub(super) fn live_lines_spoken(
    t: &Theme,
    text: impl Into<SharedString>,
    spoken: String,
    max_lines: usize,
) -> Div {
    live_line_as(t, text, Some(spoken), max_lines, LIVE_DOT)
}

pub(super) fn live_lines(t: &Theme, text: impl Into<SharedString>, max_lines: usize) -> Div {
    live_line_as(t, text, None, max_lines, LIVE_DOT)
}

const LIVE_DOT: f32 = 7.;

fn live_line_as(
    t: &Theme,
    text: impl Into<SharedString>,
    spoken: Option<String>,
    max_lines: usize,
    dot: f32,
) -> Div {
    let hidden = spoken.is_some();
    ui::sm(t)
        .when_some(spoken, |d, spoken| {
            d.a11y(gpui::A11y::labeled(gpui::Role::Label, spoken))
        })
        .flex()
        .items_start()
        .gap(px(6.))
        .child(
            div()
                .debug_selector(|| "live-dot".into())
                .flex_none()
                // The line of `ui::sm` is 17 px high.
                .mt(px((17. - dot) / 2.))
                .size(px(dot))
                .rounded_full()
                .bg(c(t.colors.positive)),
        )
        .child(
            div()
                .when(hidden, |d| d.a11y_hidden())
                .flex_1()
                .min_w_0()
                .child(crate::fit::fit_text(text.into(), max_lines)),
        )
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

pub(super) fn one_column(window: &Window) -> bool {
    f32::from(window.viewport_size().width) < ONE_COLUMN_BELOW
}
#[cfg(test)]
#[path = "quit_stores_a_choice_tests.rs"]
mod quit_stores_a_choice_tests;

#[cfg(test)]
#[path = "not_stored_after_close_tests.rs"]
mod not_stored_after_close_tests;

#[cfg(test)]
#[path = "quit_with_a_refused_choice_tests.rs"]
mod quit_with_a_refused_choice_tests;

#[cfg(test)]
#[path = "switch_keeps_the_server_of_a_change_tests.rs"]
mod switch_keeps_the_server_of_a_change_tests;

#[cfg(test)]
#[path = "reload_tests.rs"]
mod reload_tests;

#[cfg(test)]
#[path = "save_order_tests.rs"]
mod save_order_tests;

#[cfg(test)]
#[path = "late_load_tests.rs"]
mod late_load_tests;

#[cfg(test)]
#[path = "unread_tests.rs"]
mod unread_tests;

#[cfg(test)]
#[path = "refused_slider_tests.rs"]
mod refused_slider_tests;
