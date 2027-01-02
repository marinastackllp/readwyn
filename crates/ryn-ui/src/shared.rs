use std::sync::Arc;
use std::time::Duration;

use gpui::{App, AppContext, Entity, EventEmitter, Global};
use ryn_api::{
    Appearance, Backend, Connection, DeviceInfo, DeviceOptions, LibraryId, ReaderSettings,
};
use ryn_view::book::BookTarget;
use ryn_view::book::picked_colours::PickedColours;
use ryn_view::edit::watched::WatchedBackend;
use ryn_view::failure::Try;
use ryn_view::long_tasks::LongTasks;
use ryn_view::open_stores::OpenStores;
use ryn_view::reader::source::{DeletedHighlight, UndoHighlight};
use ryn_view::reader::unsaved::{NoteStore, UnsavedNotes};
use ryn_view::settings::actions::AppearanceStore;
use ryn_view::settings::notices::SettingsNotices;
use ryn_view::store_order::{StoreOrder, StoreRead};
use ryn_view::sync::option_orders::DeviceOptionOrders;

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Appearance(Appearance),
    Libraries,
    Connection(Connection),
    Reader(ReaderSettings),
    Ereaders,
    /// Not [`Change::Ereaders`]: with the library on another computer, its full load sends two
    /// copies of the device.
    EreaderOptions,
    /// A choice for all e-readers, before its store. [`Change::EreaderOptions`] comes after the
    /// store.
    DefaultOptions(DeviceOptions),
    Devices(Vec<DeviceInfo>),
    Server,
    HighlightDeleted(Result<Box<DeletedHighlight>, String>),
    HighlightUndone {
        undo: Box<UndoHighlight>,
        error: Option<String>,
    },
    CurrentLibrary(Option<LibraryId>),
    ImportCalibre,
    OpenLibrary(LibraryId),
    Services,
    ServiceKey(String),
    Library3d(ryn_api::Library3dSettings),
    NoteNotStored(String),
    HighlightStoredAfterClose(BookTarget),
    HighlightNotStored(String),
    BookmarkNotStored(String),
    WordNotStored(String),
    SettingNotStored(String),
    VoiceOfSettingsNotStored(Try, String),
    PlaceNotStored(String),
    Languages,
}

impl Change {
    /// The library did not take a change of the user, and the view of that change is closed.
    pub(crate) fn is_refusal(&self) -> bool {
        match self {
            Change::HighlightDeleted(deleted) => deleted.is_err(),
            Change::HighlightUndone { error, .. } => error.is_some(),
            Change::NoteNotStored(_)
            | Change::HighlightNotStored(_)
            | Change::BookmarkNotStored(_)
            | Change::WordNotStored(_)
            | Change::SettingNotStored(_)
            | Change::VoiceOfSettingsNotStored(..)
            | Change::PlaceNotStored(_) => true,
            _ => false,
        }
    }
}

#[derive(Default)]
pub struct Hub {
    pub current_library: Option<LibraryId>,
    reader: Option<ReaderSettings>,
}

impl EventEmitter<Change> for Hub {}

struct HubHandle(Entity<Hub>);

impl Global for HubHandle {}

pub fn hub(cx: &mut App) -> Entity<Hub> {
    if let Some(handle) = cx.try_global::<HubHandle>() {
        return handle.0.clone();
    }
    let hub = cx.new(|_| Hub::default());
    cx.set_global(HubHandle(hub.clone()));
    hub
}

pub fn publish(change: Change, cx: &mut App) {
    let hub = hub(cx);
    hub.update(cx, |hub, cx| {
        match &change {
            Change::CurrentLibrary(library) => hub.current_library = library.clone(),
            Change::Reader(settings) => hub.reader = Some(*settings),
            Change::Connection(connection) => unsaved_notes(cx).show_computer(connection),
            _ => {}
        }
        cx.emit(change);
    });
}

/// The settings for a reader that opens. No [`Change::Reader`] reaches a reader before its open ends,
/// so the settings that its open read can miss the last choice of the user.
pub fn settings_of_open(
    read: &StoreRead,
    settings: ReaderSettings,
    cx: &mut App,
) -> ReaderSettings {
    if read.has_last_choice() {
        return settings;
    }
    hub(cx).read(cx).reader.unwrap_or(settings)
}

struct TypedNotes(UnsavedNotes);

impl Global for TypedNotes {}

/// For a page that opens now: it keeps the computer that the windows show.
pub fn unsaved_notes(cx: &mut App) -> UnsavedNotes {
    if let Some(notes) = cx.try_global::<TypedNotes>() {
        return notes.0.of_shown_computer();
    }
    let notes = UnsavedNotes::default();
    cx.set_global(TypedNotes(notes.clone()));
    notes
}

#[derive(Default)]
struct AppStores(OpenStores);

impl Global for AppStores {}

pub fn open_stores(cx: &mut App) -> OpenStores {
    cx.default_global::<AppStores>().0.clone()
}

pub fn set_open_stores(stores: OpenStores, cx: &mut App) {
    cx.set_global(AppStores(stores));
}

#[derive(Default)]
struct AppTasks(LongTasks);

impl Global for AppTasks {}

pub fn long_tasks(cx: &mut App) -> LongTasks {
    cx.default_global::<AppTasks>().0.clone()
}

#[derive(Default)]
struct AppColours(PickedColours);

impl Global for AppColours {}

pub fn picked_colours(cx: &mut App) -> PickedColours {
    cx.default_global::<AppColours>().0.clone()
}

pub(crate) fn publish_note_end(note: &NoteStore, cx: &mut App) {
    let change = match note.failure() {
        Some(why) => Change::NoteNotStored(why),
        None => Change::HighlightStoredAfterClose(note.target.clone()),
    };
    publish(change, cx);
}

/// For the whole app: more than one window stores the same value.
#[derive(Default)]
pub struct StoreOrders {
    pub appearance: StoreOrder,
    pub reader: StoreOrder,
    pub device_options: DeviceOptionOrders,
    pub on_connect: StoreOrder,
    pub library3d: StoreOrder,
    pub libraries: StoreOrder,
    pub dictionaries: StoreOrder,
}

impl Global for StoreOrders {}

pub fn store_orders(cx: &mut App) -> &StoreOrders {
    cx.default_global::<StoreOrders>()
}

/// The wait before the next read, after a read that missed the last choice of the user.
pub const READ_AGAIN_AFTER: Duration = Duration::from_millis(500);

#[derive(Default)]
struct AppSettingsNotices(SettingsNotices);

impl Global for AppSettingsNotices {}

pub fn settings_notices(cx: &mut App) -> SettingsNotices {
    cx.default_global::<AppSettingsNotices>().0.clone()
}

#[derive(Default)]
struct AppAppearance(AppearanceStore);

impl Global for AppAppearance {}

pub fn appearance_store(cx: &mut App) -> AppearanceStore {
    cx.default_global::<AppAppearance>().0.clone()
}

struct AppBackend(Arc<dyn Backend>);

impl Global for AppBackend {}

pub(crate) fn watched(backend: Arc<dyn Backend>, cx: &mut App) -> Arc<dyn Backend> {
    let writes = open_stores(cx).detail_writes();
    Arc::new(WatchedBackend::new(backend, writes))
}

pub fn set_backend(backend: Arc<dyn Backend>, cx: &mut App) {
    if !cx.has_global::<AppBackend>() {
        let backend = watched(backend, cx);
        cx.set_global(AppBackend(backend));
    }
}

pub fn backend(cx: &App) -> Option<Arc<dyn Backend>> {
    cx.try_global::<AppBackend>().map(|b| b.0.clone())
}
