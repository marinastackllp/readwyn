//! The Settings window (`.mwin` with `.ptabs`): Appearance, Language, Reading,
//! Accessibility, Libraries, 3D library, E-readers, Reading services, and Other devices. ⌘,, "Settings…" in the app menu ([`crate::menus`]), and Settings in the sidebar open it. The app has one
//! Settings window: ⌘, brings it to the front. The window title is "Settings"
//! ([`window_title`]); the title row shows the name of the tab. The window takes the
//! height of its tab.
//!
//! The window loads what it shows from the backend, and publishes each change on the hub
//! of [`crate::shared`], so the library window shows it at once.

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
use ryn_view::settings::actions as settings_actions;
use ryn_view::settings::devices::{MacKind, mac_kind};
use ryn_view::settings::state::{
    self, Confirm, ConfirmRun, Confirmed, Editing, NameSave, NameSaved, Reload, SettingsEscape,
    SettingsList, SettingsState, SharedChange, Tab, TabLoad, TickLoad, confirm_text,
};

use crate::assets::{Icon, icon};
use crate::background;
use crate::input::{InputEvent, TextInput};
use crate::job_notice;
use crate::listen::picker::{PickerEvent, VoicePickerSheet};
use crate::shared::{self, Change};
use crate::sheet;
use crate::theme::{self, Theme};
use crate::ui::{self, Kind, Size, TextStyled, c};

pub(crate) mod accessibility;
mod appearance;
mod devices;
mod ereaders;
mod language;
mod libraries;
mod library3d;
mod reader_apps;
mod reading;
mod reading_services;
mod reveal;
mod service_key;
mod speak;
mod window_size;

use window_size::{max_height, resize_keep_top};

pub use reader_apps::ReaderAppsView;
pub use service_key::ServiceKeyFields;

actions!(readwyn_settings, [CloseSettings, Dismiss]);

pub const SETTINGS_CONTEXT: &str = "SettingsWindow";

/// The width of the window (`.mwin`), in px of layout. The window grows by the zoom of
/// Larger text inside the display (`crate::a11y::apply_zoom_to`).
pub const WIDTH: f32 = 880.0;
/// The window controls of macOS, from the top left corner: in the middle of the 40 px
/// title row (`.tbar .top`), 20 px in.
pub const CONTROLS_INSET: (f32, f32) = (20.0, 13.0);
/// The width of the label column of a form row (`.fr`).
const LABEL_COLUMN: f32 = 160.0;
/// A layout narrower than this has the form in one column (`.form.one`). The window of
/// [`WIDTH`] grows by the zoom up to 95 % of the width of the display
/// (`crate::a11y::apply_zoom_to`), so its layout is narrower than 700 px if the display is
/// narrower than 737 px × the zoom: at 200 %, a display of 1440 × 900 or smaller; at 175 %,
/// a display of 1280 × 800 or smaller (`SettingsLarger175.dc.html`). The name of each group
/// then stands over its rows.
pub const ONE_COLUMN_BELOW: f32 = 700.0;
/// A layout narrower than this has the tabs closer (`.ptabs.tight`), because the nine
/// tabs of the normal look (about 863 px with the padding of the bar) would not keep one
/// row. The tight tabs (about 723 px) keep one row down to Larger text at 150 %
/// (`SettingsLarger150.dc.html`). At 175 % and 200 % (694 px and 608 px of layout) they
/// wrap to two rows (`SettingsLarger175.dc.html`, `SettingsLarger200.dc.html`).
pub const TIGHT_TABS_BELOW: f32 = 870.0;
/// The sample address that the empty address field of Other devices shows.
const SAMPLE_ADDRESS: &str = "192.168.1.20:7313";
/// The ticks of [`SettingsWindow::poll`] after the first change until the note of
/// [`SettingsWindow::note_applied`] shows: 0.5 s to 1 s. Shown in the frame of the change,
/// the note comes before the name of the new choice.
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

/// The icon of `tab` in the tab row (`.ptabs`).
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

/// The icon of a Mac with the name `name`: the icon of its kind.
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

/// Opens the Settings window at `tab`, or brings the open one to the front and shows
/// `tab` there. Without `tab`, the window shows the tab that it shows, or Appearance.
/// Before a window gave the app its backend, it does nothing.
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

/// Opens Settings › Reading at Speak, its last section: "Voices…" of the reader and "First
/// download a voice in Settings" of the book screen.
pub fn open_speak(cx: &mut App) {
    if let Some(handle) = open(Some(Tab::Reading), cx) {
        let _ = handle.update(cx, |view, _, cx| {
            view.scroll_to_end = true;
            cx.notify();
        });
    }
}

/// Opens Settings › Libraries with the row of a new library open and the focus in its
/// name field: "Create library…" of the library switcher (`SettingsLibrariesCreate.dc.html`).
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

/// The title of the window: "Settings". A screen reader says the title when the window
/// opens, so the reader hears that Settings opened, not only the name of a tab. The title
/// does not change with the tab: Orca says each new title, so a title with the tab would
/// say the name of the tab twice at each arrow key in the tabs (`docs/ui/accessibility.md`,
/// "The robots").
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

/// The height that the window opens with, before it measures its tab, on a screen that
/// is tall enough.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsMenu {
    Font,
    PageTurn,
    ListenAddress,
    PairLevel,
    RequestLevel(u16),
    MacLevel(u16),
    Library3dTier(u16),
    /// "Another language…" of Speak.
    SpeakLanguage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slider {
    Size,
    Spacing,
    Margins,
    LookSpeed,
}

/// The button that gets the focus when the edit of a name ends: the Rename button of the row,
/// which says the saved name, or "Create library…" for a new library that was not saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RenameTarget {
    Library(LibraryId),
    Ereader(String),
    /// "Create library…" while no library has the name, else the Rename button of the
    /// library with that name: the row of a saved library shows when the list loads again.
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
    /// The chosen size of Larger text (`accessibility::larger_text_row`).
    larger_text_focus: FocusHandle,
    /// The shown tab: the one tab stop of the tabs. The arrow keys move it.
    tab_focus: FocusHandle,
    /// The chosen item of the open menu: the menu opens with the focus on it.
    menu_focus: FocusHandle,
    /// The chosen item of each choice of one on a tab ([`radio_item`]): a tab has at most
    /// two such choices, and each holds one of these handles.
    radio_focus: [FocusHandle; 2],
    /// The items of the choice of one of `radio_focus[0]` that an arrow key chose since the
    /// focus came into the choice ([`Stepped`]): they say no hint of their group. Otherwise
    /// Orca says the long hint of Theme and of Pages again on each arrow key. The hint is
    /// said again when the focus comes back into the group.
    radio_stepped: Stepped,
    /// The sizes of Larger text that an arrow key chose since the focus came into the
    /// choice: they say no explanation of Larger text.
    larger_stepped: Stepped,
    /// The control that gets the focus once the row of an answered request goes with its
    /// Allow or Deny button (`SettingsState::answer_focus`). Otherwise Orca says only
    /// "Settings frame".
    answer_focus: FocusHandle,
    /// True once the focus went to the control of `answer_focus` for the last answer.
    answer_moved: bool,
    /// The chosen page colour of Settings › Reading (`reading::page_colour_choice`).
    page_colour_focus: FocusHandle,
    /// The form has one column at this frame ([`one_column`]).
    one_column: bool,
    /// The state that every front end shares.
    pub state: SettingsState,
    pub menu: Option<SettingsMenu>,
    edit_input: Entity<TextInput>,
    /// The field of the name of a new library: its own name and hint for a screen reader.
    new_library_input: Entity<TextInput>,
    address_input: Entity<TextInput>,
    port_input: Entity<TextInput>,
    code_input: Entity<TextInput>,
    /// True while the tab shows the code entry of a pairing: the code field took the
    /// focus when it showed.
    code_entry_shown: bool,
    /// "Disconnect…" of the card of the other device: it takes the focus when the pairing
    /// ends and the code field goes away.
    card_focus: FocusHandle,
    /// The button of [`Self::rename_target`]: the home of the focus while it shows
    /// (`Window::set_focus_home`). The name field goes away when its edit ends. Otherwise
    /// the focus goes to the window alone, and Orca says only "Settings frame".
    rename_focus: FocusHandle,
    /// The alert of the restore of a backup (`ereaders::render_restore_alert`): it takes the
    /// focus as it opens.
    restore_focus: FocusHandle,
    /// The button that gets the focus when the edit of a name ends.
    rename_target: Option<RenameTarget>,
    /// True after the first change in the window: a screen reader then hears once that a
    /// change applies at once and needs no Save ([`SettingsWindow::note_applied`]).
    applied: bool,
    /// The ticks since the first change, while the note of the change waits
    /// ([`APPLIED_NOTE_TICKS`]).
    applied_wait: Option<u8>,
    pub opds: ReaderAppsView,
    /// The fields of the sheet of a developer key (`SettingsServiceKey.dc.html`).
    keys: ServiceKeyFields,
    scroll: gpui::ScrollHandle,
    /// Where Look up draws its dictionaries ([`Self::reveal_dictionaries`]).
    dictionaries_drawn: ui::Drawn,
    dragging: Option<Slider>,
    slider_bounds: Rc<RefCell<HashMap<Slider, Bounds<Pixels>>>>,
    measured: Rc<Cell<(f32, f32)>>,
    asked_height: Option<f32>,
    /// True until the window scrolled to the end of its tab: "Voices…" opens the Speak
    /// section, the last one of Reading ([`open_speak`]).
    scroll_to_end: bool,
    /// The voice picker of "Change…", with its subscription.
    speak_picker: Option<(Entity<VoicePickerSheet>, gpui::Subscription)>,
    _subscriptions: Vec<gpui::Subscription>,
    _poll: Task<()>,
}

impl Focusable for SettingsWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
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
        // The field of a new library says that it names a new library, and how to make it:
        // named "Name" after the row of My library, it sounds like a rename of My library,
        // and the disabled Create is no tab stop.
        let new_library_input = cx.new(|cx| {
            let mut input = TextInput::new(ryn_text::text!("settings-mod-name"), cx)
                .bare()
                .a11y_label(ryn_text::text!("settings-libraries-new-name-spoken"))
                .a11y_description(ryn_text::text!("settings-libraries-new-name-hint-spoken"));
            input.set_a11y_placeholder(None);
            input
        });
        // The fields say their name: without it, a screen reader says the sample address as
        // the name of the address field, and the command beside the code ("ryn-server
        // code") as the name of the code field. The empty fields say what they hold:
        // otherwise Orca reads the sample address as if it were the text of the field, and
        // nothing says that the pairing starts by itself after the sixth digit.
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
        // The port field says its name: otherwise Orca says its sample port as its name.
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
                InputEvent::Changed(text) => {
                    if ryn_view::settings::devices::code_complete(text) {
                        this.pair_with_code(cx);
                    }
                    cx.notify();
                }
            }),
        ];
        // Another window can change what the window shows, for example the reader
        // settings in the reader: the window loads again when it comes to the front.
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.reload(cx);
            }
        }));
        let (opds, opds_subscriptions) = ReaderAppsView::new(cx);
        subscriptions.extend(opds_subscriptions);
        let (keys, keys_subscriptions) = ServiceKeyFields::new(cx);
        subscriptions.extend(keys_subscriptions);
        let focus = cx.focus_handle();
        // The window opens with the focus on its tab: a screen reader says where the reader is.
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
            speak_picker: None,
            _subscriptions: subscriptions,
            _poll: Task::ready(()),
        };
        view._poll = view.poll(cx);
        view.reload(cx);
        view
    }

    /// Scrolls the form to its end, for the screen captures of the parts at the end of a
    /// tall tab.
    pub fn scroll_to_end(&self) {
        self.scroll.scroll_to_bottom();
    }

    pub fn drawn(&self) -> bool {
        self.measured.get().1 > 0.
    }

    /// Runs `work` on a background thread, then `done` on the main thread. An error shows
    /// at the foot of the tab. A call with a `poll` name does not start while the last
    /// call of that name runs.
    fn call<T: Send + 'static>(
        &mut self,
        poll: Option<&'static str>,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        if let Some(name) = poll
            && !self.state.polls.insert(name)
        {
            return;
        }
        background::run(&self.backend, cx, work, move |view, result, cx| {
            if let Some(name) = poll {
                view.state.polls.remove(name);
            }
            if let Some(value) = view.take_result(result) {
                done(view, value, cx);
            }
            cx.notify();
        })
        .detach();
    }

    /// The value of a call that worked. An error shows at the foot of the tab.
    fn take_result<T>(&mut self, result: ApiResult<T>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.state.message = Some(error.message);
                None
            }
        }
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.load_connection(cx);
        self.load_tab(cx);
    }

    fn load_connection(&mut self, cx: &mut Context<Self>) {
        self.call(
            Some("connection"),
            cx,
            settings_actions::load_connection,
            |view, connection, cx| view.set_connection(connection, cx),
        );
    }

    /// Shows a new connection state. A tab that the level hides gives way to Other
    /// devices.
    fn set_connection(&mut self, connection: Connection, cx: &mut Context<Self>) {
        let Some(applied) = self.state.apply_connection(connection) else {
            return;
        };
        if let Some(address) = applied.address
            && self.address_input.read(cx).text().trim().is_empty()
        {
            self.address_input
                .update(cx, |input, cx| input.set_text(&address, cx));
        }
        self.tab = self.state.shown_tab(self.tab);
        if applied.other {
            self.load_tab(cx);
        }
        cx.notify();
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
            let change = match change {
                SharedChange::Libraries => Change::Libraries,
                SharedChange::Ereaders => Change::Ereaders,
                SharedChange::Server => Change::Server,
                SharedChange::Services => Change::Services,
            };
            shared::publish(change, cx);
        }
    }

    fn reload_list(&mut self, list: TabLoad, cx: &mut Context<Self>) {
        if self.tab.reloads(list) {
            self.load_list(list, cx);
        }
    }

    fn load_library3d(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            settings_actions::load_library3d,
            |view, settings, _| view.state.apply_library3d(settings),
        );
        self.load_materials(cx);
    }

    pub(super) fn load_materials(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            settings_actions::load_materials,
            |view, materials, _| view.state.apply_materials(materials),
        );
    }

    fn load_reading(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            settings_actions::load_reading,
            |view, settings, _| view.state.apply_reading(settings),
        );
        self.load_dictionaries(cx);
        self.load_speak(cx);
    }

    fn load_dictionaries(&mut self, cx: &mut Context<Self>) {
        self.call(
            Some("dictionaries"),
            cx,
            settings_actions::load_dictionaries,
            |view, dictionaries, _| view.state.apply_dictionaries(dictionaries),
        );
    }

    fn load_libraries(&mut self, cx: &mut Context<Self>) {
        self.call(
            Some("libraries"),
            cx,
            settings_actions::load_libraries,
            |view, reply, _| view.state.apply_libraries(reply),
        );
    }

    pub(super) fn load_services(&mut self, cx: &mut Context<Self>) {
        self.call(
            Some("services"),
            cx,
            settings_actions::load_services,
            |view, services, _| view.state.apply_services(services),
        );
    }

    fn load_jobs(&mut self, cx: &mut Context<Self>) {
        self.call(
            Some("jobs"),
            cx,
            settings_actions::load_jobs,
            |view, jobs, cx| {
                // A compaction that ended changed the figures of its library.
                if view.state.apply_jobs(jobs) {
                    view.load_libraries(cx);
                    shared::publish(Change::Libraries, cx);
                }
            },
        );
    }

    fn load_ereaders(&mut self, cx: &mut Context<Self>) {
        // A load that runs makes the next one wait (`poll`): the request is asked only if
        // the load goes.
        if self.state.polls.contains("ereaders") {
            return;
        }
        let asked = self.state.ereaders_request();
        self.call(
            Some("ereaders"),
            cx,
            settings_actions::load_ereaders,
            move |view, reply, _| view.state.apply_ereaders(&asked, reply),
        );
    }

    fn load_devices(&mut self, cx: &mut Context<Self>) {
        self.load_reader_apps(cx);
        self.call(
            Some("devices"),
            cx,
            settings_actions::load_devices,
            |view, reply, cx| {
                let applied = view.state.apply_devices(reply);
                if let Some(port) = applied.port {
                    let port = port.to_string();
                    view.port_input
                        .update(cx, |input, cx| input.set_text(&port, cx));
                }
                view.set_connection(applied.connection, cx);
            },
        );
    }

    /// Checks every 0.5 s what changes on its own: a download, a compaction, the
    /// requests and the devices of Readwyn server.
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
            if ticks + 1 >= APPLIED_NOTE_TICKS {
                self.applied_wait = None;
                self.applied = true;
                cx.notify();
            } else {
                self.applied_wait = Some(ticks + 1);
            }
        }
        match self.state.tick(self.tab) {
            TickLoad::Dictionaries => self.load_dictionaries(cx),
            TickLoad::Materials => self.load_materials(cx),
            TickLoad::Speak => self.load_speak(cx),
            TickLoad::Jobs => self.load_jobs(cx),
            TickLoad::Devices => self.load_devices(cx),
            TickLoad::Language => self.load_languages(cx),
            TickLoad::Nothing => {}
        }
    }

    fn on_change(&mut self, change: &Change, cx: &mut Context<Self>) {
        match change {
            Change::Appearance(_) | Change::CurrentLibrary(_) => cx.notify(),
            Change::Libraries => self.reload_list(TabLoad::Libraries, cx),
            Change::Services => self.reload_list(TabLoad::Services, cx),
            Change::Connection(connection) => self.set_connection(connection.clone(), cx),
            Change::Reader(settings) => {
                self.state.apply_reading(*settings);
                cx.notify();
            }
            Change::Ereaders | Change::EreaderOptions => self.reload_list(TabLoad::Ereaders, cx),
            Change::Devices(devices) => {
                self.state.apply_detected_devices(devices.clone());
                cx.notify();
            }
            Change::HighlightUndone { .. } => {}
            Change::Server => self.reload_list(TabLoad::Devices, cx),
            // Settings shows the change when the library window publishes
            // `Change::CurrentLibrary`.
            Change::ImportCalibre | Change::OpenLibrary(_) | Change::NoteNotStored(_) => {}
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
            // All tabs share one scroll: a tab opens at the top of its page.
            // `scroll_to_end` scrolls to the end after this, at the next draw.
            self.scroll.set_offset(gpui::point(px(0.), px(0.)));
            self.load_tab(cx);
        }
        cx.notify();
    }

    /// A change of a setting by the user: the first one in the window makes a screen reader
    /// say that a change applies at once. Nothing else says so, and a reader would look for
    /// a Save button after each change (`docs/ui/accessibility.md`, "The robots"). The note
    /// shows a moment after the change ([`APPLIED_NOTE_TICKS`]), so the screen reader says
    /// the new choice first and the note after it.
    pub(super) fn note_applied(&mut self) {
        if !self.applied && self.applied_wait.is_none() {
            self.applied_wait = Some(0);
        }
    }

    /// The note of [`Self::note_applied`]: a live status that appears once, after the first
    /// change. Its id keeps its node while the window lives, so it is said only once.
    fn applied_note(&self) -> Option<Stateful<Div>> {
        self.applied.then(|| {
            div().id("settings-applied-note").a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(ryn_text::text!("settings-mod-changes-apply-spoken"))
                    .live(gpui::Live::Polite),
            )
        })
    }

    /// The live status of the last answer to a request of Other devices: the row of the
    /// request goes, and nothing else says what the answer did. Its id keeps its node, so a
    /// new answer is said once.
    fn answer_note(&self) -> Option<Stateful<Div>> {
        self.state.answer_spoken().map(|words| {
            div().id("settings-answer-note").a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words)
                    .live(gpui::Live::Polite),
            )
        })
    }

    /// The live status "Trying again…" of the dictionaries: the button that had the focus
    /// goes, and the row alone is not said.
    fn retry_note(&self) -> Option<Stateful<Div>> {
        self.state.retry_spoken().map(|words| {
            div().id("settings-retry-note").a11y(
                gpui::A11y::new(gpui::Role::Status)
                    .label(words)
                    .live(gpui::Live::Polite),
            )
        })
    }

    /// Page Up, Page Down, Home, and End scroll the form while the focus is in it and no
    /// control takes the key. A text
    /// field and a slider take Home and End first (their binding or their key listener),
    /// and a radio group takes only the arrow keys (`ui::choice_arrow_move`).
    fn scroll_key(&mut self, event: &gpui::KeyDownEvent, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let offset = self.scroll.offset();
        let most = f32::from(self.scroll.max_offset().height);
        // A page keeps 40 px of the page before it in sight.
        let page = (f32::from(self.scroll.bounds().size.height) - 40.).max(40.);
        let y = f32::from(offset.y);
        let y = match event.keystroke.key.as_str() {
            "pageup" => y + page,
            "pagedown" => y - page,
            "home" => 0.,
            "end" => -most,
            _ => return,
        };
        self.scroll
            .set_offset(gpui::point(offset.x, px(y.clamp(-most, 0.))));
        cx.stop_propagation();
        cx.notify();
    }

    pub fn toggle_menu(&mut self, menu: SettingsMenu, cx: &mut Context<Self>) {
        self.menu = if self.menu == Some(menu) {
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

    /// Escape: the innermost open part closes. With `close_window`, Escape closes the window
    /// when nothing in it is open, as a dialog of the desktop does.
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
        // Save, Cancel, and Escape give the focus back to the button that opened the edit.
        self.rename_target = Some(RenameTarget::of(&editing));
        let input = self.name_input(&editing).clone();
        self.state.editing = Some(editing);
        input.update(cx, |input, cx| input.set_text(name, cx));
        window.focus(&input.focus_handle(cx));
        cx.notify();
    }

    /// The field of the name of `editing`: a new library has its own.
    fn name_input(&self, editing: &Editing) -> &Entity<TextInput> {
        match editing {
            Editing::NewLibrary => &self.new_library_input,
            Editing::Library(_) | Editing::Ereader(_) => &self.edit_input,
        }
    }

    /// The field of the name in edit, if any.
    fn edited_input(&self) -> &Entity<TextInput> {
        match &self.state.editing {
            Some(editing) => self.name_input(editing),
            None => &self.edit_input,
        }
    }

    /// True if the name in the field can be saved. A library name needs a character
    /// other than a space and must differ from the name of each other library, without
    /// regard to case (`state::library_name_free`). While it is false, "Create" and the Save
    /// of "Rename…" are dimmed.
    pub fn can_save_name(&self, cx: &App) -> bool {
        self.state.name_free(&self.edited_name(cx))
    }

    /// Saves the name in edit: a library name, a new library, or an e-reader name. A
    /// library name that cannot be saved keeps the edit open. The row shows the saved name
    /// at once, and its Rename button gets the focus ([`RenameTarget`]); a save that fails
    /// loads the list again, with its old name.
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
        self.call(
            None,
            cx,
            move |backend| Ok(settings_actions::save_name(backend, &request)),
            move |view, saved: ApiResult<NameSaved>, cx| match saved {
                Ok(saved) => view.run_reload(saved.reload(), cx),
                Err(error) => {
                    view.state.message = Some(error.message);
                    view.run_reload(
                        Reload {
                            list,
                            publish: None,
                        },
                        cx,
                    );
                }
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
            ConfirmRun::Call(call) => self.call(
                None,
                cx,
                move |backend| settings_actions::confirmed(backend, &call),
                |view, done: Confirmed, cx| view.run_reload(done.reload(), cx),
            ),
        }
        cx.notify();
    }

    /// The title row and the tabs (`.tbar`, `.ptabs`).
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
            // A tab whose name does not say what it holds says it as its description: the
            // voices of Speak are at the end of Reading.
            let mut a11y = gpui::A11y::labeled(gpui::Role::Tab, tab.label())
                .selected(on)
                .position(index + 1, tabs.len());
            if let Some(holds) = tab.spoken() {
                a11y = a11y.description(holds);
            }
            let mut button = div()
                // The id is the tab, not its place: a tab that goes away at a level keeps the nodes
                // of the others, so the focus does not move to the tab row.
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
                // The tab says its name: the drawn copy is hidden, or flat review reads it twice.
                .child(div().a11y_hidden().child(tab.label()));
            if on {
                button = button.bg(c(colors.accent_wash));
            } else {
                button = button.hover(move |s| s.bg(c(hover)).text_color(c(ink_hover)));
            }
            if tab == Tab::Devices && waiting {
                button = button.child(
                    div()
                        .absolute()
                        .top(px(7.))
                        .left(gpui::relative(0.5))
                        .ml(px(10.))
                        .size(px(8.))
                        .rounded_full()
                        .bg(c(colors.accent)),
                );
            }
            // Only the shown tab is a tab stop: Tab goes into the page, and the arrow keys
            // of the row show the tab after or before.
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
        // On Linux the window controls sit at the right of the title row, 8 px down
        // (`.mwin .tbar .wctl`), and the empty parts of the bar move the window. On Windows
        // the window does not resize: Close alone, in the top-right corner of the window
        // (`.mwin .tbar .wcap`).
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
                    // The selected tab says its name: the drawn copy is hidden.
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

    /// The form of the tab (`.form`), measured so the window can take its height.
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
            .children(self.state.message.clone().map(|message| {
                ui::sm(t)
                    .pt(px(8.))
                    .text_color(c(t.colors.negative))
                    .child(message)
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

    /// Gives the window the height of its toolbar and its form, at most [`max_height`]. The top edge stays in place if the window fits under it; the form scrolls
    /// if the tab is taller.
    fn fit_height(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (toolbar, form) = self.measured.get();
        if toolbar <= 0. || form <= 0. {
            return;
        }
        let mut wanted = (toolbar + form).ceil();
        // The pairing sheet, the sheet of a reader app, and the sheet of a developer key
        // need room under the toolbar: Reading services alone is shorter than the sheet of
        // its key (`SettingsServiceKey.dc.html`).
        if self.state.pairing.is_some()
            || self.opds.state.sheet.is_some()
            || self.state.service_key.sheet.is_some()
        {
            wanted = wanted.max(600.);
        }
        // The voice picker needs room for its two groups.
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
        self.menu?;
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
        let tabs = state::tabs(&self.state.connection);
        self.tab = self.state.shown_tab(self.tab);
        // The focus left the choice of one: the hint of the group is said again when the
        // focus comes back ([`Self::radio_stepped`]).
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
        // The rows of Speak load after the first frame and make the tab longer: the end
        // holds until they are drawn.
        if self.scroll_to_end && self.drawn() {
            self.scroll.scroll_to_bottom();
            if !self.state.speak.languages.is_empty() {
                self.scroll_to_end = false;
                let end = self.scroll.clone();
                window.on_next_frame(move |_, _| end.scroll_to_bottom());
            }
            cx.notify();
        }
        self.fit_height(window, cx);
        // The end of the edit of a name, by Save, Cancel, or Escape: the name field goes
        // away, and the focus goes to the button of `rename_target` in the same frame. While
        // the edit is open, the field keeps the focus.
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
                        this.slide(slider, f32::from(event.position.x), cx);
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
            .children(edges)
    }
}

pub(super) struct Rows {
    rows: Vec<AnyElement>,
    foot: Option<AnyElement>,
    /// The name of each group stands over its rows (`.form.one`).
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

    /// A row of the form (`.fr`), with an optional second line (`.fl small`). For a screen
    /// reader the row is a group with the label as its name and the second line as its
    /// description: the reader hears them when the focus goes into the row
    /// (`docs/ui/accessibility.md`, "The robots").
    fn add(&mut self, t: &Theme, label: &str, small: Option<String>, body: impl IntoElement) {
        self.add_as(t, Some(gpui::Role::Group), label, small, None, false, body);
    }

    /// A row ([`Self::add`]) that the screen reader describes with `spoken`, a text that
    /// the row does not draw: what the row holds or sets, which its drawn text does not say.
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

    /// A row whose body is one control with the name of the row, for example the slider
    /// Look speed: the row is no group, so that the screen reader says the name once.
    fn add_control(
        &mut self,
        t: &Theme,
        label: &str,
        small: Option<String>,
        body: impl IntoElement,
    ) {
        self.add_as(t, None, label, small, None, false, body);
    }

    /// A row whose body is a choice of one ([`radio_item`]): the row is the radio group, so
    /// that the screen reader says its name once.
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

    /// A row ([`Self::add`]) whose drawn second line `small` is not read: it is a fragment
    /// that means nothing without the screen ("First one that has the word"), and the first
    /// control of the body says a whole sentence in its place. Orca reads the line as a
    /// loose text of the group, and says no description of a group.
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

    /// `spoken` is the description of the row for a screen reader, if the row does not
    /// draw it; else the second line `small` is the description. Orca says no description
    /// of a group: a text that the reader must hear is also on the first control of the
    /// row. With `hide_small`, the drawn second line is not read as a loose text.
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

/// The mark of an [`option_row`]: a check box, or the item `index` of `count` of a choice
/// of one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Check(bool),
    Radio {
        on: bool,
        index: usize,
        count: usize,
    },
}

/// A checkbox or a choice with its text and an optional second line (`.opt`). For a
/// screen reader the row is the check box or the radio button: the text is its name, the
/// second line its description, and the mark its state. The name and the description are
/// apart, so the screen reader pauses between them.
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

/// An [`option_row`] whose description for a screen reader is `spoken`, not the drawn
/// second line `sub`: the second line and a sentence of its row, which Orca does not say as
/// the description of the row (`docs/ui/accessibility.md`, "The robots").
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
        // A radio button says its place first ([`radio_place`]).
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

/// An item of a choice of one (`Rows::add_choice`): the chosen item is the one tab stop
/// of its group and holds `focus`, as the size of Larger text does. The group moves the
/// choice with the arrow keys ([`ui::choice_arrow_move`]); Home and End scroll the tab
/// (`SettingsWindow::scroll_key`).
pub(super) fn radio_item(item: Stateful<Div>, on: bool, focus: &FocusHandle) -> Stateful<Div> {
    ui::roving(item, on, focus)
}

/// The description of the item `index` (from 0) of `count` of a choice of one for a screen
/// reader: its place first, "1 of 3", then `more`, if any. Orca says the place of a radio
/// button only for Where Am I, as for the sizes of Larger text (`docs/ui/accessibility.md`,
/// "The robots").
pub(super) fn radio_place(index: usize, count: usize, more: Option<&str>) -> String {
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

/// The items of a choice of one that an arrow key chose since the focus came into the
/// choice. Such an item says no hint of its group: the hint was said as the focus came in.
/// An item keeps its description while the focus leaves it: if every item lost the hint at
/// the first arrow key, Orca would say the changed description of the item that the focus
/// left before the next item.
#[derive(Debug, Default)]
pub(super) struct Stepped(Vec<usize>);

impl Stepped {
    /// An arrow key chose the item `to` from the item `from`.
    pub(super) fn step(&mut self, from: usize, to: usize) {
        if from != to && !self.0.contains(&to) {
            self.0.push(to);
        }
    }

    /// True if the item `index` says the hint of its group.
    pub(super) fn hints(&self, index: usize) -> bool {
        !self.0.contains(&index)
    }

    /// The focus left the choice.
    fn clear(&mut self) {
        self.0.clear();
    }
}

/// A button in a row of a list that says the item that it acts on: "Rename…" is
/// "Rename Kobo Libra Colour…" for a screen reader. `disabled` is the state of the button.
pub(super) fn spoken_button(button: Stateful<Div>, name: String, disabled: bool) -> Stateful<Div> {
    button.a11y(gpui::A11y::labeled(gpui::Role::Button, name).disabled(disabled))
}

/// A [`spoken_button`] that is the first control of the row of a list: its description
/// says the row `row` in words, without the name ("Open now. 21 books, 13 MB."). Orca says
/// the description of the focused control and none of the row, so the row text is not
/// heard on Tab without it (settings-libraries-row-text, ereader-row-name-loose-text).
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

/// A button that opens a menu of choices: its name says the setting and the chosen value
/// ("Font: Literata"), and its description says that it opens a menu.
pub(super) fn menu_button(button: Stateful<Div>, name: String, open: bool) -> Stateful<Div> {
    button.a11y(
        gpui::A11y::labeled(gpui::Role::Button, name)
            .description(ryn_text::text!("settings-menu-button"))
            .expanded(open),
    )
}

/// Two sentences as one description for a screen reader: `first`, then `second`.
pub(super) fn sentences(first: &str, second: &str) -> String {
    ryn_text::text!("settings-sentences-spoken", first = first, second = second)
}

/// An item of a menu of choices with the name `spoken` and the description `more` for a
/// screen reader. Each item is a radio menu item, on if `chosen`, so each choice says its
/// role and its state (settings-menu-choice-only-chosen-is-radio). The chosen item holds
/// `focus`, so the menu opens with the focus on it.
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

/// Only the chosen item of a menu holds `focus`, so the menu opens with the focus on it.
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

/// The list helpers live in [`crate::ui`]: the audiobook sheet uses them too.
pub(super) use crate::ui::{list, list_row, row_text, small_button};

/// A tile with an icon or initials (`.lgm`, `.mac`).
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

/// A select (`.inp.sel`): the value and a chevron. The button says the value in its name
/// ([`menu_button`]): the drawn value is hidden, or Orca says it as a text of the panel and
/// then again in the name of the button (`docs/ui/accessibility.md`, "The robots").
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

/// A field (`.inp`) around a text input.
pub(super) fn field(t: &Theme, input: &Entity<TextInput>, window: &Window, cx: &App) -> Div {
    let focused = input.focus_handle(cx).is_focused(window);
    ui::inp(t, false, focused).child(div().flex_1().min_w_0().child(input.clone()))
}

/// A wrapper that anchors a menu `top` px under the top of `button`, on its left edge.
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

/// A [`live_lines`] that a screen reader hears as `spoken`, one text in sentences, and not
/// as its drawn words.
pub(super) fn live_lines_spoken(
    t: &Theme,
    text: impl Into<SharedString>,
    spoken: String,
    max_lines: usize,
) -> Div {
    live_line_as(t, text, Some(spoken), max_lines, LIVE_DOT)
}

/// The green dot of a live state and its text on at most `max_lines` lines. The dot stays
/// in the middle of the first line (`.live` is inline in the text of the boards).
pub(super) fn live_lines(t: &Theme, text: impl Into<SharedString>, max_lines: usize) -> Div {
    live_line_as(t, text, None, max_lines, LIVE_DOT)
}

/// The size of the dot of a live state (`.live`).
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

/// The layout of `window` is narrower than [`ONE_COLUMN_BELOW`].
pub(super) fn one_column(window: &Window) -> bool {
    f32::from(window.viewport_size().width) < ONE_COLUMN_BELOW
}
#[cfg(test)]
#[path = "unread_tests.rs"]
mod unread_tests;
